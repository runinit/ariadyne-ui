//! Pure Rust theme role resolver with WCAG 2.2 minimum enforcement and saturation diagnostics.

use super::{
    color::{ColorParseError, Rgb, Rgba, composited_contrast_ratio},
    spec::{ExecutionTone, MarketRole, SemanticSeeds, ThemeSpec, ThemeVariant, is_valid_id},
};
use crate::motion::theme_transition::ThemeMode;
use std::{error::Error, fmt};

/// Hard WCAG 2.2 AA minimum contrast ratio for normal text.
pub const WCAG_TEXT_MIN: f64 = 4.5;
/// Hard WCAG 2.2 AA minimum contrast ratio for required graphical boundaries and focus indicators.
pub const WCAG_BOUNDARY_MIN: f64 = 3.0;
/// Opacity applied to hint labels over accent-filled Bento tiles (`bento-grid.css` / `bento-builder.css`).
pub const BENTO_HINT_OPACITY: f64 = 0.78;

const DEFAULT_LIGHT_POLE: Rgb = Rgb::new(0x08, 0x0a, 0x0d);
const DEFAULT_DARK_POLE: Rgb = Rgb::WHITE;
const DEFAULT_ACCENT_INK: Rgb = Rgb::new(0x14, 0x17, 0x1b);
const DEFAULT_DEEP_POLE: Rgb = Rgb::new(0x14, 0x17, 0x1b);

/// Named role evaluated during contrast resolution or validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeRole {
    /// Primary text (`--v-text`, `--v-ink`).
    Text,
    /// Secondary text (`--v-text-2`, `--v-ink-soft`).
    TextSecondary,
    /// Muted text (`--v-text-3`).
    TextMuted,
    /// Interactive control boundary (`--v-edge`).
    Edge,
    /// Decorative surface hairline (`--v-border`).
    Border,
    /// Focus ring (`--v-brand`, `--ring`).
    FocusRing,
    /// Foreground ink on solid accent fills (`--v-on-accent`).
    OnAccent,
    /// Foreground hint ink at 78% opacity over accent fills (Bento tiles).
    OnAccentHint78,
    /// Accent text (`--v-accent-ink`).
    AccentInk,
    /// Olive/positive accent text (`--v-olive-ink`).
    OliveInk,
    /// Danger text (`--v-danger-ink`).
    DangerInk,
    /// Selection foreground (`--sel-ink`).
    SelectionInk,
    /// Selection boundary (`--sel-edge`).
    SelectionEdge,
    /// Primary action foreground paired with primary action face.
    PrimaryAction,
    /// Status ok foreground.
    StatusOkInk,
    /// Status warn foreground.
    StatusWarnInk,
    /// Status danger foreground.
    StatusDangerInk,
    /// Status info foreground.
    StatusInfoInk,
    /// Status pending foreground.
    StatusPendingInk,
    /// Semantic positive chart series (`--chart-positive`).
    ChartPositive,
    /// Semantic negative chart series (`--chart-negative`).
    ChartNegative,
    /// Semantic neutral chart series (`--chart-neutral`).
    ChartNeutral,
    /// Rising price ink (`--v-market-up`).
    MarketUp,
    /// Falling price ink (`--v-market-down`).
    MarketDown,
    /// Unchanged price ink (`--v-market-flat`).
    MarketFlat,
    /// Bid quote ink (`--v-market-bid`).
    MarketBid,
    /// Ask quote ink (`--v-market-ask`).
    MarketAsk,
    /// Filled order ink (`--v-exec-filled`).
    ExecFilled,
    /// Partially filled order ink (`--v-exec-partial`).
    ExecPartial,
    /// Working order ink (`--v-exec-working`).
    ExecWorking,
    /// Stale feed ink (`--v-exec-stale`).
    ExecStale,
    /// Rejected order ink (`--v-exec-rejected`).
    ExecRejected,
}

impl fmt::Display for ThemeRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Text => "text",
            Self::TextSecondary => "text-secondary",
            Self::TextMuted => "text-muted",
            Self::Edge => "edge",
            Self::Border => "border",
            Self::FocusRing => "focus-ring",
            Self::OnAccent => "on-accent",
            Self::OnAccentHint78 => "on-accent-hint-78",
            Self::AccentInk => "accent-ink",
            Self::OliveInk => "olive-ink",
            Self::DangerInk => "danger-ink",
            Self::SelectionInk => "selection-ink",
            Self::SelectionEdge => "selection-edge",
            Self::PrimaryAction => "primary-action",
            Self::StatusOkInk => "status-ok-ink",
            Self::StatusWarnInk => "status-warn-ink",
            Self::StatusDangerInk => "status-danger-ink",
            Self::StatusInfoInk => "status-info-ink",
            Self::StatusPendingInk => "status-pending-ink",
            Self::ChartPositive => "chart-positive",
            Self::ChartNegative => "chart-negative",
            Self::ChartNeutral => "chart-neutral",
            Self::MarketUp => "market-up",
            Self::MarketDown => "market-down",
            Self::MarketFlat => "market-flat",
            Self::MarketBid => "market-bid",
            Self::MarketAsk => "market-ask",
            Self::ExecFilled => "exec-filled",
            Self::ExecPartial => "exec-partial",
            Self::ExecWorking => "exec-working",
            Self::ExecStale => "exec-stale",
            Self::ExecRejected => "exec-rejected",
        })
    }
}

/// Named surface against which a [`ThemeRole`] contrast check was evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContrastBackground {
    /// Page canvas (`--v-canvas`).
    Canvas,
    /// Card/popover paper (`--v-paper`).
    Paper,
    /// Inset surface (`--v-beige`).
    Inset,
    /// Selection tint (`--sel-bg`).
    Selection,
    /// Primary action face.
    ActionFace,
    /// Accent fill slot (`0 = pink`, `1 = olive`, `2 = blue`, `3 = yellow`).
    Accent(usize),
    /// Status ok background (`--status-ok-bg`).
    StatusOkBg,
    /// Status warn background (`--status-warn-bg`).
    StatusWarnBg,
    /// Status danger background (`--status-danger-bg`).
    StatusDangerBg,
    /// Status info background (`--status-info-bg`).
    StatusInfoBg,
    /// Status pending background (`--status-pending-bg`).
    StatusPendingBg,
    /// Rising price tint (`--v-market-up-soft`).
    MarketUpSoft,
    /// Falling price tint (`--v-market-down-soft`).
    MarketDownSoft,
    /// Unchanged price tint (`--v-market-flat-soft`).
    MarketFlatSoft,
    /// Bid quote tint (`--v-market-bid-soft`).
    MarketBidSoft,
    /// Ask quote tint (`--v-market-ask-soft`).
    MarketAskSoft,
    /// Filled order tint (`--v-exec-filled-bg`).
    ExecFilledBg,
    /// Partially filled order tint (`--v-exec-partial-bg`).
    ExecPartialBg,
    /// Working order tint (`--v-exec-working-bg`).
    ExecWorkingBg,
    /// Stale feed tint (`--v-exec-stale-bg`).
    ExecStaleBg,
    /// Rejected order tint (`--v-exec-rejected-bg`).
    ExecRejectedBg,
}

impl fmt::Display for ContrastBackground {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Canvas => f.write_str("canvas"),
            Self::Paper => f.write_str("paper"),
            Self::Inset => f.write_str("inset"),
            Self::Selection => f.write_str("selection"),
            Self::ActionFace => f.write_str("action-face"),
            Self::Accent(idx) => write!(f, "accent-{idx}"),
            Self::StatusOkBg => f.write_str("status-ok-bg"),
            Self::StatusWarnBg => f.write_str("status-warn-bg"),
            Self::StatusDangerBg => f.write_str("status-danger-bg"),
            Self::StatusInfoBg => f.write_str("status-info-bg"),
            Self::StatusPendingBg => f.write_str("status-pending-bg"),
            Self::MarketUpSoft => f.write_str("market-up-soft"),
            Self::MarketDownSoft => f.write_str("market-down-soft"),
            Self::MarketFlatSoft => f.write_str("market-flat-soft"),
            Self::MarketBidSoft => f.write_str("market-bid-soft"),
            Self::MarketAskSoft => f.write_str("market-ask-soft"),
            Self::ExecFilledBg => f.write_str("exec-filled-bg"),
            Self::ExecPartialBg => f.write_str("exec-partial-bg"),
            Self::ExecWorkingBg => f.write_str("exec-working-bg"),
            Self::ExecStaleBg => f.write_str("exec-stale-bg"),
            Self::ExecRejectedBg => f.write_str("exec-rejected-bg"),
        }
    }
}

/// Measured contrast record for one role/background pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContrastCheck {
    /// Role measured.
    pub role: ThemeRole,
    /// Background surface measured against.
    pub background: ContrastBackground,
    /// Final foreground colour before alpha compositing.
    pub foreground: Rgb,
    /// Final background colour.
    pub background_color: Rgb,
    /// Alpha applied when compositing `foreground` over `background_color`.
    pub opacity: f64,
    /// Achieved WCAG 2.2 contrast ratio on the final composited colour.
    pub achieved: f64,
    /// Preferred target ratio requested by the contrast slider.
    pub preferred: f64,
    /// Hard WCAG 2.2 minimum ratio (`4.5`, `3.0`, or `0.0` for decorative hairlines).
    pub required: f64,
}

/// Non-fatal diagnostic emitted during theme resolution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ContrastDiagnostic {
    /// The ink pole cleared WCAG minimums but could not reach the preferred contrast target.
    PreferredSaturated {
        /// Affected role.
        role: ThemeRole,
        /// Background where the target saturated.
        background: ContrastBackground,
        /// Requested preferred contrast ratio.
        preferred: f64,
        /// Highest achievable contrast ratio at the ink pole.
        achieved: f64,
        /// Hard WCAG minimum that was still satisfied.
        required: f64,
    },
    /// An accent fill was minimally lifted so `on_accent` clears `4.5:1` solid and at 78% opacity.
    AccentFillLifted {
        /// Accent slot index (`0..4`).
        index: usize,
        /// Source accent hex colour.
        from: Rgb,
        /// Adjusted accent fill meeting both solid and 78% hint minimums.
        to: Rgb,
        /// Minimum achieved contrast across solid and 78% opacity.
        achieved_hint_78: f64,
    },
}

/// Validation or resolution failure returned by colour and theme constructors.
#[derive(Clone, Debug, PartialEq)]
pub enum ThemeError {
    /// A hex colour or alpha failed validation.
    InvalidColor(ColorParseError),
    /// A theme or variant identifier failed validation.
    InvalidId(String),
    /// Contrast level was non-finite.
    InvalidContrast(f64),
    /// An explicit caller override failed a hard WCAG 2.2 minimum on final composited colours.
    UnsafeOverride {
        /// Failing role.
        role: ThemeRole,
        /// Failing background.
        background: ContrastBackground,
        /// Override foreground colour.
        foreground: Rgb,
        /// Background colour evaluated against.
        background_color: Rgb,
        /// Opacity applied during compositing.
        opacity: f64,
        /// Achieved contrast ratio.
        achieved: f64,
        /// Required WCAG 2.2 minimum contrast ratio.
        required: f64,
    },
    /// Even the extreme ink pole could not satisfy the required WCAG 2.2 minimum.
    UnachievableMinimum {
        /// Failing role.
        role: ThemeRole,
        /// Failing background.
        background: ContrastBackground,
        /// Highest achievable contrast ratio.
        achieved: f64,
        /// Required WCAG 2.2 minimum contrast ratio.
        required: f64,
    },
}

impl From<ColorParseError> for ThemeError {
    fn from(value: ColorParseError) -> Self {
        Self::InvalidColor(value)
    }
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidColor(err) => write!(f, "{err}"),
            Self::InvalidId(id) => {
                write!(
                    f,
                    "invalid theme or variant id {id:?} (expected [a-z0-9-_]+)"
                )
            }
            Self::InvalidContrast(value) => {
                write!(f, "contrast must be finite, got {value}")
            }
            Self::UnsafeOverride {
                role,
                background,
                foreground,
                background_color,
                opacity,
                achieved,
                required,
            } => write!(
                f,
                "override for role `{role}` on `{background}` ({foreground} at opacity {opacity:.2} over {background_color}) achieved {achieved:.2}:1, below required {required:.1}:1"
            ),
            Self::UnachievableMinimum {
                role,
                background,
                achieved,
                required,
            } => write!(
                f,
                "role `{role}` on `{background}` cannot reach required {required:.1}:1 (best {achieved:.2}:1)"
            ),
        }
    }
}

impl Error for ThemeError {}

/// Resolved face and foreground colour pair for a primary interactive action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionPair {
    /// Action background face colour.
    pub face: Rgb,
    /// Action foreground text/icon colour.
    pub foreground: Rgb,
}

/// Fully resolved token set, contrast measurements, and diagnostics for one variant.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedTheme {
    /// Variant identifier that produced this resolution.
    pub variant_id: String,
    /// Base luminance mode (`Light` or `Dark`).
    pub mode: ThemeMode,
    /// Clamped contrast setting in `0.0..=100.0`.
    pub contrast: f64,
    /// Resolved primary action face/foreground pair.
    pub primary_action: ActionPair,
    /// Resolved four accent fill colours `[pink, olive, blue, yellow]`.
    pub accents: [Rgb; 4],
    /// Exact 79 Cojeev CSS custom properties in canonical order.
    core_vars: Vec<(&'static str, String)>,
    /// Dedicated semantic and scale chart custom properties.
    chart_vars: Vec<(&'static str, String)>,
    /// Market and execution foregrounds paired with their tinted backgrounds.
    market_vars: Vec<(&'static str, String)>,
    /// Core, chart, and market custom properties in declaration order.
    all_vars: Vec<(&'static str, String)>,
    /// Pre-formatted inline CSS declaration string (`--k:v;...`).
    inline_css: String,
    /// Measured contrast checks for all validated role/background pairs.
    checks: Vec<ContrastCheck>,
    /// Non-fatal saturation and fill-lift diagnostics.
    diagnostics: Vec<ContrastDiagnostic>,
}

impl ResolvedTheme {
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn empty_fallback(mode: ThemeMode, contrast: f64) -> Self {
        Self {
            variant_id: if mode == ThemeMode::Dark {
                "paper-dark".to_string()
            } else {
                "paper-light".to_string()
            },
            mode,
            contrast,
            primary_action: ActionPair {
                face: if mode == ThemeMode::Dark {
                    Rgb::new(0xf0, 0xa4, 0xcc)
                } else {
                    Rgb::new(0x26, 0x28, 0x2d)
                },
                foreground: if mode == ThemeMode::Dark {
                    Rgb::new(0x14, 0x17, 0x1b)
                } else {
                    Rgb::new(0xf8, 0xf6, 0xf1)
                },
            },
            accents: [
                Rgb::new(0xf0, 0xa4, 0xcc),
                Rgb::new(0xa8, 0xbc, 0x75),
                Rgb::new(0x95, 0xba, 0xe8),
                Rgb::new(0xf1, 0xd3, 0x69),
            ],
            core_vars: Vec::new(),
            chart_vars: Vec::new(),
            market_vars: Vec::new(),
            all_vars: Vec::new(),
            inline_css: String::new(),
            checks: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    /// Returns all resolved core, chart, market and execution CSS custom properties.
    pub fn css_vars(&self) -> &[(&'static str, String)] {
        &self.all_vars
    }

    /// Returns the exact 79 Cojeev core CSS custom properties matching `tokens.css`.
    pub fn core_79_css_vars(&self) -> &[(&'static str, String)] {
        &self.core_vars
    }

    /// Returns the dedicated chart CSS custom properties (`--chart-*`).
    pub fn chart_css_vars(&self) -> &[(&'static str, String)] {
        &self.chart_vars
    }

    /// Returns the ten market and execution foreground/background pairs in CSS order.
    pub fn market_css_vars(&self) -> &[(&'static str, String)] {
        &self.market_vars
    }

    /// Returns the pre-formatted CSS custom property declarations for inline `style`.
    pub fn inline_style(&self) -> &str {
        &self.inline_css
    }

    /// Looks up a single resolved CSS custom property value by token name.
    pub fn token(&self, name: &str) -> Option<&str> {
        self.all_vars
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Returns all measured contrast checks.
    pub fn checks(&self) -> &[ContrastCheck] {
        &self.checks
    }

    /// Returns all non-fatal contrast diagnostics (preferred saturation and fill lifts).
    pub fn diagnostics(&self) -> &[ContrastDiagnostic] {
        &self.diagnostics
    }

    /// Returns `true` when any role saturated below its preferred contrast target.
    pub fn has_saturation(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diag| matches!(diag, ContrastDiagnostic::PreferredSaturated { .. }))
    }
}

/// Resolves the appropriate variant from `spec` for `mode` at `contrast`.
pub fn resolve_theme(
    spec: &ThemeSpec,
    mode: ThemeMode,
    contrast: f64,
) -> Result<ResolvedTheme, ThemeError> {
    resolve_variant(spec.variant_for(mode, None), contrast)
}

fn default_semantics(dark: bool, accents: [Rgb; 4]) -> SemanticSeeds {
    let _ = dark;
    SemanticSeeds {
        positive: accents[1],
        negative: Rgb::new(0xd7, 0x47, 0x3c),
        negative_fill: Rgb::new(0xb9, 0x2d, 0x28),
        negative_ink_seed: Rgb::new(0xdb, 0x51, 0x46),
        alert_surface: Rgb::new(0xe8, 0x8b, 0x7a),
        warning: accents[3],
        info: accents[2],
        neutral: None,
    }
}

fn bisect_ink(seed: Rgb, end: Rgb, surfaces: &[Rgb], target: f64) -> Rgb {
    if surfaces.iter().all(|&bg| seed.contrast_ratio(bg) >= target) {
        return seed;
    }
    let mut low = 0.0;
    let mut high = 1.0;
    for _ in 0..18 {
        let mid = (low + high) / 2.0;
        let candidate = seed.mix(end, mid);
        if surfaces
            .iter()
            .all(|&bg| candidate.contrast_ratio(bg) >= target)
        {
            high = mid;
        } else {
            low = mid;
        }
    }
    seed.mix(end, high)
}

#[allow(clippy::too_many_arguments)]
fn resolve_checked_ink(
    role: ThemeRole,
    seed: Rgb,
    explicit: Option<Rgb>,
    end: Rgb,
    surfaces: &[(ContrastBackground, Rgb)],
    preferred: f64,
    required: f64,
    checks: &mut Vec<ContrastCheck>,
    diagnostics: &mut Vec<ContrastDiagnostic>,
) -> Result<Rgb, ThemeError> {
    if let Some(ov) = explicit {
        for &(bg_kind, bg_color) in surfaces {
            let achieved = ov.contrast_ratio(bg_color);
            if required > 0.0 && achieved < required {
                return Err(ThemeError::UnsafeOverride {
                    role,
                    background: bg_kind,
                    foreground: ov,
                    background_color: bg_color,
                    opacity: 1.0,
                    achieved,
                    required,
                });
            }
            checks.push(ContrastCheck {
                role,
                background: bg_kind,
                foreground: ov,
                background_color: bg_color,
                opacity: 1.0,
                achieved,
                preferred,
                required,
            });
        }
        return Ok(ov);
    }

    let bg_colors: Vec<Rgb> = surfaces.iter().map(|&(_, c)| c).collect();
    let resolved = bisect_ink(seed, end, &bg_colors, preferred);
    for &(bg_kind, bg_color) in surfaces {
        let achieved = resolved.contrast_ratio(bg_color);
        let pole_best = end.contrast_ratio(bg_color);
        if required > 0.0 && achieved < required {
            return Err(ThemeError::UnachievableMinimum {
                role,
                background: bg_kind,
                achieved: achieved.max(pole_best),
                required,
            });
        }
        if preferred > 0.0 && pole_best < preferred {
            diagnostics.push(ContrastDiagnostic::PreferredSaturated {
                role,
                background: bg_kind,
                preferred,
                achieved,
                required,
            });
        }
        checks.push(ContrastCheck {
            role,
            background: bg_kind,
            foreground: resolved,
            background_color: bg_color,
            opacity: 1.0,
            achieved,
            preferred,
            required,
        });
    }
    Ok(resolved)
}

fn min_accent_hint_contrast(ink: Rgb, accents: [Rgb; 4]) -> f64 {
    accents
        .into_iter()
        .map(|bg| {
            ink.contrast_ratio(bg)
                .min(composited_contrast_ratio(ink, BENTO_HINT_OPACITY, bg))
        })
        .fold(f64::INFINITY, f64::min)
}

fn lift_accent_for_ink(accent: Rgb, ink: Rgb, target_pole: Rgb) -> Rgb {
    let clears = |candidate: Rgb| {
        ink.contrast_ratio(candidate) >= WCAG_TEXT_MIN
            && composited_contrast_ratio(ink, BENTO_HINT_OPACITY, candidate) >= WCAG_TEXT_MIN
    };
    if clears(accent) {
        return accent;
    }
    let mut low = 0.0;
    let mut high = 1.0;
    for _ in 0..18 {
        let mid = (low + high) / 2.0;
        let candidate = accent.mix(target_pole, mid);
        if clears(candidate) {
            high = mid;
        } else {
            low = mid;
        }
    }
    accent.mix(target_pole, high)
}

/// Resolves a single [`ThemeVariant`] at `contrast` (`0.0..=100.0`).
pub fn resolve_variant(variant: &ThemeVariant, contrast: f64) -> Result<ResolvedTheme, ThemeError> {
    if !is_valid_id(&variant.id) {
        return Err(ThemeError::InvalidId(variant.id.clone()));
    }
    if !contrast.is_finite() {
        return Err(ThemeError::InvalidContrast(contrast));
    }
    let clamped_contrast = contrast.clamp(0.0, 100.0);
    let amount = clamped_contrast / 100.0;
    let dark = variant.mode == ThemeMode::Dark;

    let canvas = variant.surfaces.canvas;
    let paper = variant.surfaces.paper;
    let inset = variant.surfaces.inset;
    let end = variant.ink_pole.unwrap_or(if dark {
        DEFAULT_DARK_POLE
    } else {
        DEFAULT_LIGHT_POLE
    });
    let seed = variant.foreground_seed;
    let surfaces = [
        (ContrastBackground::Canvas, canvas),
        (ContrastBackground::Paper, paper),
        (ContrastBackground::Inset, inset),
    ];

    let mut checks = Vec::with_capacity(96);
    let mut diagnostics = Vec::new();

    // 1. Resolve accent fills & on-accent foreground (including 78% Bento hint opacity).
    let raw_accents = variant.accents.as_array();
    let (accent_ink_fg, resolved_accents) =
        if let Some(explicit_on_accent) = variant.overrides.on_accent {
            for (idx, bg) in raw_accents.into_iter().enumerate() {
                let solid = explicit_on_accent.contrast_ratio(bg);
                if solid < WCAG_TEXT_MIN {
                    return Err(ThemeError::UnsafeOverride {
                        role: ThemeRole::OnAccent,
                        background: ContrastBackground::Accent(idx),
                        foreground: explicit_on_accent,
                        background_color: bg,
                        opacity: 1.0,
                        achieved: solid,
                        required: WCAG_TEXT_MIN,
                    });
                }
                let hint_78 = composited_contrast_ratio(explicit_on_accent, BENTO_HINT_OPACITY, bg);
                if hint_78 < WCAG_TEXT_MIN {
                    return Err(ThemeError::UnsafeOverride {
                        role: ThemeRole::OnAccentHint78,
                        background: ContrastBackground::Accent(idx),
                        foreground: explicit_on_accent,
                        background_color: bg,
                        opacity: BENTO_HINT_OPACITY,
                        achieved: hint_78,
                        required: WCAG_TEXT_MIN,
                    });
                }
                checks.push(ContrastCheck {
                    role: ThemeRole::OnAccent,
                    background: ContrastBackground::Accent(idx),
                    foreground: explicit_on_accent,
                    background_color: bg,
                    opacity: 1.0,
                    achieved: solid,
                    preferred: WCAG_TEXT_MIN,
                    required: WCAG_TEXT_MIN,
                });
                checks.push(ContrastCheck {
                    role: ThemeRole::OnAccentHint78,
                    background: ContrastBackground::Accent(idx),
                    foreground: explicit_on_accent,
                    background_color: bg,
                    opacity: BENTO_HINT_OPACITY,
                    achieved: hint_78,
                    preferred: WCAG_TEXT_MIN,
                    required: WCAG_TEXT_MIN,
                });
            }
            (explicit_on_accent, raw_accents)
        } else {
            let dark_min = min_accent_hint_contrast(DEFAULT_ACCENT_INK, raw_accents);
            let chosen_ink = if dark_min >= WCAG_TEXT_MIN {
                DEFAULT_ACCENT_INK
            } else {
                let light_min = min_accent_hint_contrast(Rgb::WHITE, raw_accents);
                if light_min > dark_min {
                    Rgb::WHITE
                } else {
                    DEFAULT_ACCENT_INK
                }
            };
            let lift_pole = if chosen_ink == DEFAULT_ACCENT_INK {
                if dark { Rgb::WHITE } else { paper }
            } else {
                DEFAULT_LIGHT_POLE
            };
            let mut adjusted = raw_accents;
            for (idx, color) in adjusted.iter_mut().enumerate() {
                let original = *color;
                let lifted = lift_accent_for_ink(original, chosen_ink, lift_pole);
                let solid = chosen_ink.contrast_ratio(lifted);
                let hint_78 = composited_contrast_ratio(chosen_ink, BENTO_HINT_OPACITY, lifted);
                if lifted != original {
                    diagnostics.push(ContrastDiagnostic::AccentFillLifted {
                        index: idx,
                        from: original,
                        to: lifted,
                        achieved_hint_78: hint_78,
                    });
                }
                if solid < WCAG_TEXT_MIN {
                    return Err(ThemeError::UnachievableMinimum {
                        role: ThemeRole::OnAccent,
                        background: ContrastBackground::Accent(idx),
                        achieved: solid,
                        required: WCAG_TEXT_MIN,
                    });
                }
                if hint_78 < WCAG_TEXT_MIN {
                    return Err(ThemeError::UnachievableMinimum {
                        role: ThemeRole::OnAccentHint78,
                        background: ContrastBackground::Accent(idx),
                        achieved: hint_78,
                        required: WCAG_TEXT_MIN,
                    });
                }
                checks.push(ContrastCheck {
                    role: ThemeRole::OnAccent,
                    background: ContrastBackground::Accent(idx),
                    foreground: chosen_ink,
                    background_color: lifted,
                    opacity: 1.0,
                    achieved: solid,
                    preferred: WCAG_TEXT_MIN,
                    required: WCAG_TEXT_MIN,
                });
                checks.push(ContrastCheck {
                    role: ThemeRole::OnAccentHint78,
                    background: ContrastBackground::Accent(idx),
                    foreground: chosen_ink,
                    background_color: lifted,
                    opacity: BENTO_HINT_OPACITY,
                    achieved: hint_78,
                    preferred: WCAG_TEXT_MIN,
                    required: WCAG_TEXT_MIN,
                });
                *color = lifted;
            }
            (chosen_ink, adjusted)
        };

    let [pink, olive, blue, yellow] = resolved_accents;
    let semantics = variant
        .semantics
        .unwrap_or_else(|| default_semantics(dark, resolved_accents));
    let structure = variant.structure.unwrap_or_default();
    let scrim = variant.scrim.unwrap_or_else(|| {
        if dark {
            Rgba::new_const(Rgb::BLACK, 0.66)
        } else {
            Rgba::new_const(Rgb::new(19, 24, 32), 0.46)
        }
    });

    // 2. Resolve text inks, boundaries, focus, and semantic inks.
    let ov = variant.overrides;
    let text = resolve_checked_ink(
        ThemeRole::Text,
        seed,
        ov.text,
        end,
        &surfaces,
        8.0 + amount * 7.0,
        WCAG_TEXT_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let secondary = resolve_checked_ink(
        ThemeRole::TextSecondary,
        seed,
        ov.text_secondary,
        end,
        &surfaces,
        5.0 + amount * 4.0,
        WCAG_TEXT_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let muted = resolve_checked_ink(
        ThemeRole::TextMuted,
        seed,
        ov.text_muted,
        end,
        &surfaces,
        4.6 + amount * 2.4,
        WCAG_TEXT_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let edge = resolve_checked_ink(
        ThemeRole::Edge,
        inset,
        ov.edge,
        end,
        &surfaces,
        3.1 + amount * 1.8,
        WCAG_BOUNDARY_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let line = resolve_checked_ink(
        ThemeRole::Border,
        inset,
        ov.border,
        end,
        &surfaces[..2],
        1.45 + amount * 0.9,
        0.0,
        &mut checks,
        &mut diagnostics,
    )?;
    let brand = resolve_checked_ink(
        ThemeRole::FocusRing,
        pink,
        ov.focus_ring,
        end,
        &surfaces,
        4.6,
        WCAG_BOUNDARY_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let accent_text = resolve_checked_ink(
        ThemeRole::AccentInk,
        pink,
        ov.accent_ink,
        end,
        &surfaces,
        4.6 + amount * 2.0,
        WCAG_TEXT_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let olive_text = resolve_checked_ink(
        ThemeRole::OliveInk,
        olive,
        ov.olive_ink,
        end,
        &surfaces,
        4.6 + amount * 2.0,
        WCAG_TEXT_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let danger_text = resolve_checked_ink(
        ThemeRole::DangerInk,
        semantics.negative_ink_seed,
        ov.danger_ink,
        end,
        &surfaces,
        4.6,
        WCAG_TEXT_MIN,
        &mut checks,
        &mut diagnostics,
    )?;

    let default_weight = if dark { 0.12 } else { 0.13 };
    let tint = |accent: Rgb, weight: f64| paper.mix(accent, weight);
    let selection = ov
        .selection_bg
        .unwrap_or_else(|| tint(pink, if dark { 0.17 } else { 0.24 }));
    let selection_ink = resolve_checked_ink(
        ThemeRole::SelectionInk,
        text,
        ov.selection_ink,
        end,
        &[(ContrastBackground::Selection, selection)],
        7.0 + amount * 3.0,
        WCAG_TEXT_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let sel_edge_surfaces = [
        (ContrastBackground::Canvas, canvas),
        (ContrastBackground::Paper, paper),
        (ContrastBackground::Inset, inset),
        (ContrastBackground::Selection, selection),
    ];
    let selection_edge = resolve_checked_ink(
        ThemeRole::SelectionEdge,
        pink,
        ov.selection_edge,
        end,
        &sel_edge_surfaces,
        3.1,
        WCAG_BOUNDARY_MIN,
        &mut checks,
        &mut diagnostics,
    )?;

    // 3. Validate primary action face/foreground pair.
    let (default_face, default_fg) = if dark {
        (pink, accent_ink_fg)
    } else {
        (text, canvas)
    };
    let action_face = ov.action_face.unwrap_or(default_face);
    let action_foreground = ov.action_foreground.unwrap_or(default_fg);
    let action_ratio = action_foreground.contrast_ratio(action_face);
    if action_ratio < WCAG_TEXT_MIN {
        if ov.action_face.is_some() || ov.action_foreground.is_some() {
            return Err(ThemeError::UnsafeOverride {
                role: ThemeRole::PrimaryAction,
                background: ContrastBackground::ActionFace,
                foreground: action_foreground,
                background_color: action_face,
                opacity: 1.0,
                achieved: action_ratio,
                required: WCAG_TEXT_MIN,
            });
        }
        return Err(ThemeError::UnachievableMinimum {
            role: ThemeRole::PrimaryAction,
            background: ContrastBackground::ActionFace,
            achieved: action_ratio,
            required: WCAG_TEXT_MIN,
        });
    }
    checks.push(ContrastCheck {
        role: ThemeRole::PrimaryAction,
        background: ContrastBackground::ActionFace,
        foreground: action_foreground,
        background_color: action_face,
        opacity: 1.0,
        achieved: action_ratio,
        preferred: WCAG_TEXT_MIN,
        required: WCAG_TEXT_MIN,
    });

    // 4. Build exact 79 Cojeev core tokens matching tokens.css.
    let text_hex = text.to_hex();
    let secondary_hex = secondary.to_hex();
    let muted_hex = muted.to_hex();
    let edge_hex = edge.to_hex();
    let line_hex = line.to_hex();
    let paper_hex = paper.to_hex();
    let canvas_hex = canvas.to_hex();
    let inset_hex = inset.to_hex();
    let selection_hex = selection.to_hex();
    let accent_ink_hex = accent_ink_fg.to_hex();

    let beige_2 = if dark {
        canvas.mix(paper, 0.45)
    } else {
        canvas.mix(inset, 0.55)
    };
    let mut core_vars: Vec<(&'static str, String)> = vec![
        ("--v-canvas", canvas_hex.clone()),
        ("--v-paper", paper_hex.clone()),
        ("--v-beige", inset_hex.clone()),
        ("--v-beige-2", beige_2.to_hex()),
        ("--v-cream-pill", paper_hex.clone()),
        ("--v-text", text_hex.clone()),
        ("--v-text-2", secondary_hex.clone()),
        ("--v-text-3", muted_hex.clone()),
        ("--v-ink", text_hex),
        ("--v-ink-soft", secondary_hex.clone()),
        ("--v-on-ink", canvas_hex),
        ("--v-border", line_hex.clone()),
        ("--v-edge", edge_hex.clone()),
        ("--v-on-accent", accent_ink_hex.clone()),
        ("--v-brand", brand.to_hex()),
        ("--v-accent-ink", accent_text.to_hex()),
        ("--v-olive-ink", olive_text.to_hex()),
        ("--v-disabled-face", inset_hex.clone()),
        ("--v-disabled-ink", muted_hex.clone()),
        ("--v-disabled-edge", edge_hex),
        ("--v-disabled-fill", inset_hex.clone()),
        ("--btn-disabled-ink", muted_hex.clone()),
        ("--unavail-ink", muted_hex.clone()),
        ("--alert-ink", secondary_hex.clone()),
        ("--nav-group-ink", muted_hex),
        ("--v-skel-face", inset_hex),
        ("--v-skel-sheen", paper_hex.clone()),
        ("--v-skel-edge", line_hex),
        ("--sel-bg", selection_hex),
        ("--sel-ink", selection_ink.to_hex()),
        ("--sel-edge", selection_edge.to_hex()),
        ("--switch-knob", paper_hex.clone()),
        ("--switch-knob-on", accent_ink_hex),
        ("--v-structure", structure.surface.to_hex()),
        ("--on-structure", structure.foreground.to_hex()),
        ("--structure-text", structure.text.to_hex()),
        ("--structure-quiet", structure.quiet.to_hex()),
        ("--structure-line", structure.line.to_hex()),
        ("--sidebar-muted", structure.muted.to_hex()),
        ("--surface-quiet", paper_hex),
        ("--surface-work", tint(blue, default_weight).to_hex()),
        (
            "--surface-automation",
            tint(yellow, default_weight).to_hex(),
        ),
        ("--surface-memory", tint(olive, default_weight).to_hex()),
        ("--surface-library", tint(pink, default_weight).to_hex()),
        ("--surface-ai", tint(blue, default_weight).to_hex()),
        (
            "--surface-alert",
            tint(semantics.alert_surface, default_weight).to_hex(),
        ),
        ("--v-danger", semantics.negative.to_hex()),
        ("--v-danger-fill", semantics.negative_fill.to_hex()),
        ("--v-danger-ink", danger_text.to_hex()),
        (
            "--v-danger-soft",
            tint(semantics.negative, default_weight).to_hex(),
        ),
        ("--v-scrim", scrim.to_css()),
        ("--glide-bg", structure.glide_bg.to_hex()),
        ("--glide-fg", structure.glide_fg.to_hex()),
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
    for (idx, (base_k, deep_k, soft_k)) in tone_keys.into_iter().enumerate() {
        let color = resolved_accents[idx];
        core_vars.push((base_k, color.to_hex()));
        core_vars.push((deep_k, color.mix(DEFAULT_DEEP_POLE, 0.12).to_hex()));
        core_vars.push((soft_k, tint(color, soft_weight).to_hex()));
    }

    let status_defs = [
        (
            ThemeRole::StatusOkInk,
            ContrastBackground::StatusOkBg,
            "--status-ok-bg",
            "--status-ok-ink",
            semantics.positive,
        ),
        (
            ThemeRole::StatusWarnInk,
            ContrastBackground::StatusWarnBg,
            "--status-warn-bg",
            "--status-warn-ink",
            semantics.warning,
        ),
        (
            ThemeRole::StatusDangerInk,
            ContrastBackground::StatusDangerBg,
            "--status-danger-bg",
            "--status-danger-ink",
            semantics.negative,
        ),
        (
            ThemeRole::StatusInfoInk,
            ContrastBackground::StatusInfoBg,
            "--status-info-bg",
            "--status-info-ink",
            semantics.info,
        ),
        (
            ThemeRole::StatusPendingInk,
            ContrastBackground::StatusPendingBg,
            "--status-pending-bg",
            "--status-pending-ink",
            semantics.neutral.unwrap_or(secondary),
        ),
    ];
    for (role, bg_kind, bg_k, ink_k, status_seed) in status_defs {
        let bg = tint(status_seed, default_weight);
        let ink = resolve_checked_ink(
            role,
            status_seed,
            None,
            end,
            &[(bg_kind, bg)],
            5.0 + amount * 2.0,
            WCAG_TEXT_MIN,
            &mut checks,
            &mut diagnostics,
        )?;
        core_vars.push((bg_k, bg.to_hex()));
        core_vars.push((ink_k, ink.to_hex()));
    }

    // 5. Resolve independent semantic & scale chart roles.
    let chart_spec = variant.charts.unwrap_or_default();
    let default_cat = [pink, blue, olive, yellow, text];
    let cat: [Rgb; 5] =
        std::array::from_fn(|i| chart_spec.categorical[i].unwrap_or(default_cat[i]));
    let chart_pos = resolve_checked_ink(
        ThemeRole::ChartPositive,
        chart_spec.positive.unwrap_or(semantics.positive),
        None,
        end,
        &surfaces[..2],
        WCAG_BOUNDARY_MIN,
        WCAG_BOUNDARY_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let chart_neg = resolve_checked_ink(
        ThemeRole::ChartNegative,
        chart_spec.negative.unwrap_or(semantics.negative),
        None,
        end,
        &surfaces[..2],
        WCAG_BOUNDARY_MIN,
        WCAG_BOUNDARY_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let chart_neu = resolve_checked_ink(
        ThemeRole::ChartNeutral,
        chart_spec.neutral.unwrap_or(secondary),
        None,
        end,
        &surfaces[..2],
        WCAG_BOUNDARY_MIN,
        WCAG_BOUNDARY_MIN,
        &mut checks,
        &mut diagnostics,
    )?;
    let seq = chart_spec.sequential.unwrap_or([
        paper.mix(cat[1], 0.18),
        paper.mix(cat[1], 0.36),
        paper.mix(cat[1], 0.56),
        paper.mix(cat[1], 0.78),
        cat[1],
    ]);
    let div = chart_spec
        .diverging
        .unwrap_or([chart_neg, inset, chart_pos]);

    let chart_vars = vec![
        ("--chart-1", cat[0].to_hex()),
        ("--chart-2", cat[1].to_hex()),
        ("--chart-3", cat[2].to_hex()),
        ("--chart-4", cat[3].to_hex()),
        ("--chart-5", cat[4].to_hex()),
        ("--chart-positive", chart_pos.to_hex()),
        ("--chart-negative", chart_neg.to_hex()),
        ("--chart-neutral", chart_neu.to_hex()),
        ("--chart-seq-1", seq[0].to_hex()),
        ("--chart-seq-2", seq[1].to_hex()),
        ("--chart-seq-3", seq[2].to_hex()),
        ("--chart-seq-4", seq[3].to_hex()),
        ("--chart-seq-5", seq[4].to_hex()),
        ("--chart-div-neg", div[0].to_hex()),
        ("--chart-div-mid", div[1].to_hex()),
        ("--chart-div-pos", div[2].to_hex()),
    ];

    // 6. Financial text must also work outside its paired tint, e.g. in plain table cells.
    let down = Rgb::new(0xc7, 0x43, 0x54);
    let neutral = semantics.neutral.unwrap_or(secondary);
    let market = |role: MarketRole| (role.token_name(), role.soft_token_name(), 4.8);
    let execution = |tone: ExecutionTone| (tone.token_name(), tone.bg_token_name(), 5.0);
    let market_defs = [
        (
            ThemeRole::MarketUp,
            ContrastBackground::MarketUpSoft,
            semantics.positive,
            market(MarketRole::Up),
        ),
        (
            ThemeRole::MarketDown,
            ContrastBackground::MarketDownSoft,
            down,
            market(MarketRole::Down),
        ),
        (
            ThemeRole::MarketFlat,
            ContrastBackground::MarketFlatSoft,
            neutral,
            market(MarketRole::Flat),
        ),
        (
            ThemeRole::MarketBid,
            ContrastBackground::MarketBidSoft,
            semantics.info.mix(semantics.positive, 0.45),
            market(MarketRole::Bid),
        ),
        (
            ThemeRole::MarketAsk,
            ContrastBackground::MarketAskSoft,
            semantics.warning.mix(down, 0.45),
            market(MarketRole::Ask),
        ),
        (
            ThemeRole::ExecFilled,
            ContrastBackground::ExecFilledBg,
            semantics.positive,
            execution(ExecutionTone::Filled),
        ),
        (
            ThemeRole::ExecPartial,
            ContrastBackground::ExecPartialBg,
            semantics.info,
            execution(ExecutionTone::Partial),
        ),
        (
            ThemeRole::ExecWorking,
            ContrastBackground::ExecWorkingBg,
            semantics.warning,
            execution(ExecutionTone::Working),
        ),
        (
            ThemeRole::ExecStale,
            ContrastBackground::ExecStaleBg,
            neutral,
            execution(ExecutionTone::Stale),
        ),
        (
            ThemeRole::ExecRejected,
            ContrastBackground::ExecRejectedBg,
            Rgb::new(0xa8, 0x3b, 0x62),
            execution(ExecutionTone::Rejected),
        ),
    ];
    let mut market_vars = Vec::with_capacity(market_defs.len() * 2);
    for (role, bg_kind, seed, (ink_key, bg_key, base)) in market_defs {
        let bg = tint(seed, default_weight);
        let ink = resolve_checked_ink(
            role,
            seed,
            None,
            end,
            &[surfaces[0], surfaces[1], surfaces[2], (bg_kind, bg)],
            base + amount * 2.0,
            WCAG_TEXT_MIN,
            &mut checks,
            &mut diagnostics,
        )?;
        market_vars.push((ink_key, ink.to_hex()));
        market_vars.push((bg_key, bg.to_hex()));
    }

    let mut all_vars = Vec::with_capacity(core_vars.len() + chart_vars.len() + market_vars.len());
    all_vars.extend(core_vars.iter().cloned());
    all_vars.extend(chart_vars.iter().cloned());
    all_vars.extend(market_vars.iter().cloned());

    let mut inline_css = String::with_capacity(all_vars.len() * 24);
    for (name, value) in &all_vars {
        inline_css.push_str(name);
        inline_css.push(':');
        inline_css.push_str(value);
        inline_css.push(';');
    }

    Ok(ResolvedTheme {
        variant_id: variant.id.clone(),
        mode: variant.mode,
        contrast: clamped_contrast,
        primary_action: ActionPair {
            face: action_face,
            foreground: action_foreground,
        },
        accents: resolved_accents,
        core_vars,
        chart_vars,
        market_vars,
        all_vars,
        inline_css,
        checks,
        diagnostics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::presets::{
        builtin_themes, paper_theme, rose_pine_dawn_variant, rose_pine_moon_variant,
    };

    #[test]
    fn paper_core_tokens_count_is_exactly_79_and_chart_roles_are_present() {
        let light = resolve_theme(&paper_theme(), ThemeMode::Light, 60.0).unwrap();
        let dark = resolve_theme(&paper_theme(), ThemeMode::Dark, 60.0).unwrap();
        assert_eq!(light.core_79_css_vars().len(), 79);
        assert_eq!(dark.core_79_css_vars().len(), 79);
        assert_eq!(light.token("--v-scrim"), Some("rgba(19,24,32,.46)"));
        assert_eq!(dark.token("--v-scrim"), Some("rgba(0,0,0,.66)"));
        assert_eq!(light.token("--chart-1"), Some("#b76e97"));
        assert_eq!(light.token("--chart-2"), Some("#3d91dd"));
        assert_eq!(light.token("--chart-positive"), Some("#016766"));
        assert_eq!(light.token("--chart-div-pos"), Some("#85955f"));
        assert!(light.token("--chart-negative").is_some());
        assert!(light.token("--chart-neutral").is_some());
    }

    #[test]
    fn rose_pine_moon_reports_saturation_while_clearing_wcag_minimum() {
        let resolved = resolve_variant(&rose_pine_moon_variant(), 60.0).unwrap();
        assert!(resolved.has_saturation());
        assert!(resolved.diagnostics().iter().any(|d| matches!(
            d,
            ContrastDiagnostic::PreferredSaturated {
                role: ThemeRole::Text,
                background: ContrastBackground::Inset,
                ..
            }
        )));
        for check in resolved.checks() {
            if check.required > 0.0 {
                assert!(
                    check.achieved >= check.required,
                    "{} on {} achieved {} < {}",
                    check.role,
                    check.background,
                    check.achieved,
                    check.required
                );
            }
        }
    }

    #[test]
    fn rose_pine_dawn_lifts_accent_fills_for_78_percent_bento_hint() {
        let resolved = resolve_variant(&rose_pine_dawn_variant(), 60.0).unwrap();
        assert!(
            resolved
                .diagnostics()
                .iter()
                .any(|d| matches!(d, ContrastDiagnostic::AccentFillLifted { .. }))
        );
        for check in resolved.checks() {
            if check.role == ThemeRole::OnAccentHint78 {
                assert!(
                    check.achieved >= WCAG_TEXT_MIN,
                    "hint 78% on {} achieved {}",
                    check.background,
                    check.achieved
                );
            }
        }
    }

    #[test]
    fn unsafe_explicit_overrides_fail_with_role_and_background() {
        let mut variant = paper_theme().light;
        variant.overrides.text = Some(Rgb::new(0xee, 0xe9, 0xe1));
        let err = resolve_variant(&variant, 60.0).unwrap_err();
        assert!(matches!(
            err,
            ThemeError::UnsafeOverride {
                role: ThemeRole::Text,
                ..
            }
        ));

        let mut edge_variant = paper_theme().light;
        edge_variant.overrides.edge = Some(Rgb::new(0xe0, 0xe0, 0xe0));
        assert!(matches!(
            resolve_variant(&edge_variant, 60.0),
            Err(ThemeError::UnsafeOverride {
                role: ThemeRole::Edge,
                ..
            })
        ));

        // Solid contrast on #B4637A with #14171B is 4.29 (wait: try #d7827e solid=6.32, 78%=4.44!).
        let mut hint_variant = rose_pine_dawn_variant();
        hint_variant.overrides.on_accent = Some(Rgb::new(0x14, 0x17, 0x1b));
        let err = resolve_variant(&hint_variant, 60.0).unwrap_err();
        assert!(matches!(
            err,
            ThemeError::UnsafeOverride {
                role: ThemeRole::OnAccentHint78,
                background: ContrastBackground::Accent(0),
                ..
            }
        ));
    }

    #[test]
    fn all_builtin_themes_clear_wcag_minimums_and_reject_non_finite_contrast() {
        for theme in builtin_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                assert!(matches!(
                    resolve_theme(&theme, mode, f64::NAN),
                    Err(ThemeError::InvalidContrast(_))
                ));
                let resolved = resolve_theme(&theme, mode, 60.0).unwrap();
                for check in resolved.checks() {
                    if check.required > 0.0 {
                        assert!(
                            check.achieved >= check.required,
                            "{}/{mode:?} {} on {} = {}",
                            theme.id,
                            check.role,
                            check.background,
                            check.achieved
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn beige_2_never_collides_with_canvas_paper_or_inset() {
        for theme in builtin_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let resolved = resolve_theme(&theme, mode, 60.0).unwrap();
                let beige_2 = resolved.token("--v-beige-2").unwrap();
                for role in ["--v-canvas", "--v-paper", "--v-beige"] {
                    assert_ne!(
                        beige_2,
                        resolved.token(role).unwrap(),
                        "{}/{mode:?}: --v-beige-2 collided with {role} ({beige_2})",
                        theme.id
                    );
                }
            }
        }
    }
}
