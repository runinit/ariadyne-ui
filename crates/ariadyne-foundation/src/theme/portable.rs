//! Versioned portable JSON theme preset codec and deterministic CSS exporter.
//!
//! Uses manual [`serde_json::Value`] encoding/decoding (without `serde` derive proc-macros) so
//! complete light/dark theme specifications and presentation axes round-trip deterministically and
//! fail strictly on malformed markup, unsupported versions, invalid colours, or WCAG violations.

use super::{
    color::{Rgb, Rgba},
    presentation::{Density, MotionPolicy, PresentationPreset},
    resolve::{ThemeError, resolve_theme},
    spec::{
        ChartPaletteSpec, RoleOverrides, SemanticSeeds, StructureColors, ThemeAccents, ThemeId,
        ThemeSpec, ThemeSurfaces, ThemeVariant,
    },
};
use crate::{
    motion::theme_transition::ThemeMode,
    surface::{ControlRadius, SurfaceStyle, SurfaceTreatment},
};
use serde_json::{Map, Number, Value};
use std::{collections::BTreeMap, error::Error, fmt, fmt::Write as _};

/// Current schema version for serialized [`PortableThemePreset`] payloads.
pub const PORTABLE_THEME_VERSION: u32 = 1;

/// Validation or resolution error returned by [`PortableThemePreset`] and CSS export helpers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PortableThemeError {
    /// Input was not syntactically valid JSON.
    InvalidJson(String),
    /// Root JSON value was not an object.
    NonObjectPayload,
    /// Schema `version` was missing, non-integer, or did not match [`PORTABLE_THEME_VERSION`].
    UnsupportedVersion(Option<u64>),
    /// Required field was absent or `null`.
    MissingField(&'static str),
    /// Field held an unexpected JSON type or invalid structure.
    InvalidField {
        /// Dotted JSON field path.
        field: &'static str,
        /// Human-readable validation failure detail.
        reason: String,
    },
    /// Theme identifier failed [`ThemeId`] validation.
    InvalidThemeId(String),
    /// Variant identifier failed [`ThemeId`] validation.
    InvalidVariantId(String),
    /// Colour string was not a strict `#RGB` or `#RRGGBB` hex value.
    InvalidHexColor {
        /// Dotted JSON field path.
        field: &'static str,
        /// Offending value rendered for diagnostics.
        value: String,
    },
    /// Contrast value was missing, non-numeric, non-finite, or outside `0.0..=100.0`.
    InvalidContrast(String),
    /// Mode string was neither `"light"` nor `"dark"`.
    InvalidMode(String),
    /// Variant `mode` did not match its `light` / `dark` slot.
    InvalidVariantMode {
        /// Dotted JSON field path.
        field: &'static str,
        /// Expected mode name (`"light"` or `"dark"`).
        expected: &'static str,
        /// Actual mode value encountered.
        got: String,
    },
    /// Density value was invalid or unknown.
    InvalidDensity(String),
    /// Motion policy value was invalid or unknown.
    InvalidMotionPolicy(String),
    /// Surface radius or treatment value was invalid or unknown.
    InvalidSurface(String),
    /// Theme resolution rejected the preset (for example an unsafe low-contrast override).
    Theme(String),
}

impl From<ThemeError> for PortableThemeError {
    fn from(value: ThemeError) -> Self {
        Self::Theme(value.to_string())
    }
}

impl fmt::Display for PortableThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(err) => write!(f, "invalid portable theme JSON: {err}"),
            Self::NonObjectPayload => f.write_str("portable theme payload must be a JSON object"),
            Self::UnsupportedVersion(v) => {
                write!(f, "unsupported portable theme version: {v:?}")
            }
            Self::MissingField(field) => write!(f, "missing required field `{field}`"),
            Self::InvalidField { field, reason } => {
                write!(f, "invalid field `{field}`: {reason}")
            }
            Self::InvalidThemeId(id) => {
                write!(f, "invalid theme id {id:?} (expected [a-z0-9-_]+)")
            }
            Self::InvalidVariantId(id) => {
                write!(f, "invalid variant id {id:?} (expected [a-z0-9-_]+)")
            }
            Self::InvalidHexColor { field, value } => {
                write!(
                    f,
                    "invalid hex colour for `{field}`: {value:?} (expected #RGB or #RRGGBB)"
                )
            }
            Self::InvalidContrast(detail) => {
                write!(f, "contrast must be finite and within 0..=100 ({detail})")
            }
            Self::InvalidMode(mode) => {
                write!(f, "invalid theme mode {mode:?} (expected light or dark)")
            }
            Self::InvalidVariantMode {
                field,
                expected,
                got,
            } => {
                write!(f, "field `{field}` must be {expected:?}, got {got:?}")
            }
            Self::InvalidDensity(density) => {
                write!(f, "invalid theme density {density:?}")
            }
            Self::InvalidMotionPolicy(motion) => {
                write!(f, "invalid motion policy {motion:?}")
            }
            Self::InvalidSurface(surface) => {
                write!(f, "invalid surface setting {surface:?}")
            }
            Self::Theme(message) => f.write_str(message),
        }
    }
}

impl Error for PortableThemeError {}

/// Complete portable theme preset pairing light/dark [`ThemeVariant`] specs with presentation axes.
#[derive(Clone, Debug, PartialEq)]
pub struct PortableThemePreset {
    /// Schema version ([`PORTABLE_THEME_VERSION`]).
    pub version: u32,
    /// Stable ASCII theme identifier (`[a-z0-9-_]+`).
    pub id: String,
    /// Human-readable theme display name.
    pub name: String,
    /// Concise theme description.
    pub description: String,
    /// Contrast target in `0.0..=100.0`.
    pub contrast: f64,
    /// Optional explicit luminance mode override.
    pub mode: Option<ThemeMode>,
    /// Layout density preference.
    pub density: Density,
    /// Motion policy preference.
    pub motion: MotionPolicy,
    /// Optional control corner radius preset.
    pub radius: Option<ControlRadius>,
    /// Optional surface treatment override (`Adaptive` or `Rigid`).
    pub treatment: Option<SurfaceTreatment>,
    /// Light-mode colour variant specification.
    pub light: ThemeVariant,
    /// Dark-mode colour variant specification.
    pub dark: ThemeVariant,
}

impl PortableThemePreset {
    /// Builds a portable v1 preset from a [`ThemeSpec`] and presentation axes.
    ///
    /// Non-finite `contrast` values fall back to `60.0`; finite values clamp to `0.0..=100.0`.
    #[must_use]
    pub fn from_theme_spec(
        spec: &ThemeSpec,
        contrast: f64,
        mode: Option<ThemeMode>,
        density: Density,
        motion: MotionPolicy,
        radius: Option<ControlRadius>,
        treatment: Option<SurfaceTreatment>,
    ) -> Self {
        let contrast = if contrast.is_finite() {
            contrast.clamp(0.0, 100.0)
        } else {
            60.0
        };
        Self {
            version: PORTABLE_THEME_VERSION,
            id: spec.id.clone(),
            name: spec.name.clone(),
            description: spec.description.clone(),
            contrast,
            mode,
            density,
            motion,
            radius,
            treatment,
            light: spec.light.clone(),
            dark: spec.dark.clone(),
        }
    }

    /// Serializes this preset as deterministic pretty-printed JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        let contrast = if self.contrast.is_finite() {
            self.contrast.clamp(0.0, 100.0)
        } else {
            60.0
        };
        let mut map = Map::new();
        map.insert("version".to_string(), Value::from(self.version));
        map.insert("id".to_string(), Value::String(self.id.clone()));
        map.insert("name".to_string(), Value::String(self.name.clone()));
        map.insert(
            "description".to_string(),
            Value::String(self.description.clone()),
        );
        map.insert("contrast".to_string(), json_f64(contrast, 60.0));
        if let Some(mode) = self.mode {
            map.insert("mode".to_string(), Value::String(mode.as_str().to_string()));
        }
        map.insert(
            "density".to_string(),
            Value::String(self.density.as_str().to_string()),
        );
        map.insert(
            "motion".to_string(),
            Value::String(self.motion.as_str().to_string()),
        );
        if let Some(radius) = self.radius {
            map.insert(
                "radius".to_string(),
                Value::String(radius_as_str(radius).to_string()),
            );
        }
        if let Some(treatment) = self.treatment {
            map.insert(
                "treatment".to_string(),
                Value::String(treatment_as_str(treatment).to_string()),
            );
        }
        map.insert("light".to_string(), encode_variant(&self.light));
        map.insert("dark".to_string(), encode_variant(&self.dark));

        let root = Value::Object(map);
        serde_json::to_string_pretty(&root).unwrap_or_else(|_| root.to_string())
    }

    /// Parses and strictly validates a v1 portable theme JSON payload.
    pub fn from_json(raw: &str) -> Result<Self, PortableThemeError> {
        let value = serde_json::from_str::<Value>(raw)
            .map_err(|err| PortableThemeError::InvalidJson(err.to_string()))?;
        let map = value
            .as_object()
            .ok_or(PortableThemeError::NonObjectPayload)?;

        let version = match map.get("version") {
            Some(Value::Number(num)) => num.as_u64(),
            _ => None,
        };
        if version != Some(u64::from(PORTABLE_THEME_VERSION)) {
            return Err(PortableThemeError::UnsupportedVersion(version));
        }

        let id = require_string(map, "id")?;
        ThemeId::new(&id).map_err(|_| PortableThemeError::InvalidThemeId(id.clone()))?;
        let name = require_string(map, "name")?;
        let description = optional_string(map, "description")?.unwrap_or_default();

        let contrast = match map.get("contrast") {
            None | Some(Value::Null) => {
                return Err(PortableThemeError::InvalidContrast("missing".to_string()));
            }
            Some(Value::Number(num)) => match num.as_f64() {
                Some(v) if v.is_finite() && (0.0..=100.0).contains(&v) => v,
                Some(v) => return Err(PortableThemeError::InvalidContrast(v.to_string())),
                None => return Err(PortableThemeError::InvalidContrast(num.to_string())),
            },
            Some(other) => return Err(PortableThemeError::InvalidContrast(other.to_string())),
        };

        let mode = match map.get("mode") {
            None | Some(Value::Null) => None,
            Some(Value::String(raw_mode)) => Some(
                ThemeMode::parse(raw_mode)
                    .ok_or_else(|| PortableThemeError::InvalidMode(raw_mode.clone()))?,
            ),
            Some(other) => return Err(PortableThemeError::InvalidMode(other.to_string())),
        };

        let density = match map.get("density") {
            None | Some(Value::Null) => Density::Standard,
            Some(Value::String(raw_density)) => Density::parse(raw_density)
                .ok_or_else(|| PortableThemeError::InvalidDensity(raw_density.clone()))?,
            Some(other) => return Err(PortableThemeError::InvalidDensity(other.to_string())),
        };

        let motion = match map.get("motion") {
            None | Some(Value::Null) => MotionPolicy::Inherit,
            Some(Value::String(raw_motion)) => MotionPolicy::parse(raw_motion)
                .ok_or_else(|| PortableThemeError::InvalidMotionPolicy(raw_motion.clone()))?,
            Some(other) => return Err(PortableThemeError::InvalidMotionPolicy(other.to_string())),
        };

        let radius = match map.get("radius") {
            None | Some(Value::Null) => None,
            Some(Value::String(raw_radius)) => Some(
                parse_radius(raw_radius)
                    .ok_or_else(|| PortableThemeError::InvalidSurface(raw_radius.clone()))?,
            ),
            Some(other) => return Err(PortableThemeError::InvalidSurface(other.to_string())),
        };

        let treatment = match map.get("treatment") {
            None | Some(Value::Null) => None,
            Some(Value::String(raw_treatment)) => Some(
                parse_treatment(raw_treatment)
                    .ok_or_else(|| PortableThemeError::InvalidSurface(raw_treatment.clone()))?,
            ),
            Some(other) => return Err(PortableThemeError::InvalidSurface(other.to_string())),
        };

        let light = decode_variant(map, "light", ThemeMode::Light)?;
        let dark = decode_variant(map, "dark", ThemeMode::Dark)?;

        Ok(Self {
            version: PORTABLE_THEME_VERSION,
            id,
            name,
            description,
            contrast,
            mode,
            density,
            motion,
            radius,
            treatment,
            light,
            dark,
        })
    }

    /// Validates identifiers, contrast bounds, variant modes, and WCAG 2.2 resolution for both
    /// light and dark variants, returning a [`ThemeSpec`] on success.
    pub fn to_theme_spec(&self) -> Result<ThemeSpec, PortableThemeError> {
        if self.version != PORTABLE_THEME_VERSION {
            return Err(PortableThemeError::UnsupportedVersion(Some(u64::from(
                self.version,
            ))));
        }
        ThemeId::new(&self.id).map_err(|_| PortableThemeError::InvalidThemeId(self.id.clone()))?;
        ThemeId::new(&self.light.id)
            .map_err(|_| PortableThemeError::InvalidVariantId(self.light.id.clone()))?;
        ThemeId::new(&self.dark.id)
            .map_err(|_| PortableThemeError::InvalidVariantId(self.dark.id.clone()))?;
        if !self.contrast.is_finite() || !(0.0..=100.0).contains(&self.contrast) {
            return Err(PortableThemeError::InvalidContrast(
                self.contrast.to_string(),
            ));
        }
        if self.light.mode != ThemeMode::Light {
            return Err(PortableThemeError::InvalidVariantMode {
                field: "light.mode",
                expected: "light",
                got: self.light.mode.as_str().to_string(),
            });
        }
        if self.dark.mode != ThemeMode::Dark {
            return Err(PortableThemeError::InvalidVariantMode {
                field: "dark.mode",
                expected: "dark",
                got: self.dark.mode.as_str().to_string(),
            });
        }
        let spec = ThemeSpec::new(
            &self.id,
            &self.name,
            &self.description,
            self.light.clone(),
            self.dark.clone(),
        );
        resolve_theme(&spec, ThemeMode::Light, self.contrast)?;
        resolve_theme(&spec, ThemeMode::Dark, self.contrast)?;
        Ok(spec)
    }

    /// Builds a composable [`PresentationPreset`] from this preset's density, motion, and surface
    /// fields. When `treatment` is [`SurfaceTreatment::Rigid`] without an explicit `radius`,
    /// defaults corners to [`ControlRadius::Soft`] so rigid rendering does not force square corners.
    #[must_use]
    pub fn to_presentation_preset(&self) -> PresentationPreset {
        let mut preset = PresentationPreset::default()
            .with_density(self.density)
            .with_motion(self.motion);
        let surface = match (self.radius, self.treatment) {
            (Some(radius), Some(SurfaceTreatment::Rigid)) => {
                Some(SurfaceStyle::from(radius).rigid())
            }
            (Some(radius), Some(SurfaceTreatment::Adaptive) | None) => {
                Some(SurfaceStyle::from(radius))
            }
            (None, Some(SurfaceTreatment::Rigid)) => Some(SurfaceStyle::soft().rigid()),
            (None, Some(SurfaceTreatment::Adaptive) | None) => None,
        };
        if let Some(surface) = surface {
            preset = preset.with_surface(surface);
        }
        preset
    }
}

/// Resolves `spec` for both light and dark modes at `contrast` and formats deterministic CSS
/// custom property blocks with sorted token keys.
pub fn export_theme_css(spec: &ThemeSpec, contrast: f64) -> Result<String, ThemeError> {
    ThemeId::new(&spec.id)?;
    let light = resolve_theme(spec, ThemeMode::Light, contrast)?;
    let dark = resolve_theme(spec, ThemeMode::Dark, contrast)?;

    let mut out = String::with_capacity(4096);
    write_css_block(&mut out, &spec.id, ThemeMode::Light, light.css_vars());
    out.push('\n');
    write_css_block(&mut out, &spec.id, ThemeMode::Dark, dark.css_vars());
    Ok(out)
}

fn write_css_block(
    out: &mut String,
    theme_id: &str,
    mode: ThemeMode,
    vars: &[(&'static str, String)],
) {
    let sorted: BTreeMap<&str, &str> = vars.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let _ = writeln!(
        out,
        "[data-theme=\"{theme_id}\"][data-mode=\"{}\"] {{",
        mode.as_str()
    );
    for (key, value) in sorted {
        let _ = writeln!(out, "  {key}: {value};");
    }
    let _ = writeln!(out, "}}");
}

fn json_f64(value: f64, fallback: f64) -> Value {
    Number::from_f64(value)
        .or_else(|| Number::from_f64(fallback))
        .map_or(Value::Null, Value::Number)
}

fn radius_as_str(radius: ControlRadius) -> &'static str {
    match radius {
        ControlRadius::Square => "square",
        ControlRadius::Soft => "soft",
        ControlRadius::Round => "round",
        ControlRadius::Pill => "pill",
    }
}

fn parse_radius(raw: &str) -> Option<ControlRadius> {
    match raw {
        "square" => Some(ControlRadius::Square),
        "soft" => Some(ControlRadius::Soft),
        "round" => Some(ControlRadius::Round),
        "pill" => Some(ControlRadius::Pill),
        _ => None,
    }
}

fn treatment_as_str(treatment: SurfaceTreatment) -> &'static str {
    match treatment {
        SurfaceTreatment::Adaptive => "adaptive",
        SurfaceTreatment::Rigid => "rigid",
    }
}

fn parse_treatment(raw: &str) -> Option<SurfaceTreatment> {
    match raw {
        "adaptive" => Some(SurfaceTreatment::Adaptive),
        "rigid" => Some(SurfaceTreatment::Rigid),
        _ => None,
    }
}

fn hex_value(rgb: Rgb) -> Value {
    Value::String(rgb.to_hex())
}

fn encode_variant(variant: &ThemeVariant) -> Value {
    let mut map = Map::new();
    map.insert("id".to_string(), Value::String(variant.id.clone()));
    map.insert("name".to_string(), Value::String(variant.name.clone()));
    map.insert(
        "mode".to_string(),
        Value::String(variant.mode.as_str().to_string()),
    );

    let mut surfaces = Map::new();
    surfaces.insert("canvas".to_string(), hex_value(variant.surfaces.canvas));
    surfaces.insert("paper".to_string(), hex_value(variant.surfaces.paper));
    surfaces.insert("inset".to_string(), hex_value(variant.surfaces.inset));
    map.insert("surfaces".to_string(), Value::Object(surfaces));

    map.insert(
        "foreground_seed".to_string(),
        hex_value(variant.foreground_seed),
    );
    if let Some(ink_pole) = variant.ink_pole {
        map.insert("ink_pole".to_string(), hex_value(ink_pole));
    }

    let mut accents = Map::new();
    accents.insert("pink".to_string(), hex_value(variant.accents.pink));
    accents.insert("olive".to_string(), hex_value(variant.accents.olive));
    accents.insert("blue".to_string(), hex_value(variant.accents.blue));
    accents.insert("yellow".to_string(), hex_value(variant.accents.yellow));
    map.insert("accents".to_string(), Value::Object(accents));

    if let Some(semantics) = variant.semantics {
        map.insert("semantics".to_string(), encode_semantics(semantics));
    }
    if let Some(charts) = variant.charts {
        map.insert("charts".to_string(), encode_charts(charts));
    }
    if let Some(structure) = variant.structure {
        map.insert("structure".to_string(), encode_structure(structure));
    }
    if let Some(scrim) = variant.scrim {
        let mut scrim_map = Map::new();
        scrim_map.insert("rgb".to_string(), hex_value(scrim.rgb()));
        scrim_map.insert("alpha".to_string(), json_f64(scrim.alpha(), 0.5));
        map.insert("scrim".to_string(), Value::Object(scrim_map));
    }
    if variant.overrides != RoleOverrides::default() {
        map.insert("overrides".to_string(), encode_overrides(variant.overrides));
    }

    Value::Object(map)
}

fn encode_semantics(s: SemanticSeeds) -> Value {
    let mut map = Map::new();
    map.insert("positive".to_string(), hex_value(s.positive));
    map.insert("negative".to_string(), hex_value(s.negative));
    map.insert("negative_fill".to_string(), hex_value(s.negative_fill));
    map.insert(
        "negative_ink_seed".to_string(),
        hex_value(s.negative_ink_seed),
    );
    map.insert("alert_surface".to_string(), hex_value(s.alert_surface));
    map.insert("warning".to_string(), hex_value(s.warning));
    map.insert("info".to_string(), hex_value(s.info));
    if let Some(neutral) = s.neutral {
        map.insert("neutral".to_string(), hex_value(neutral));
    }
    Value::Object(map)
}

fn encode_charts(c: ChartPaletteSpec) -> Value {
    let mut map = Map::new();
    let categorical = c
        .categorical
        .into_iter()
        .map(|slot| slot.map_or(Value::Null, hex_value))
        .collect();
    map.insert("categorical".to_string(), Value::Array(categorical));
    if let Some(seq) = c.sequential {
        map.insert(
            "sequential".to_string(),
            Value::Array(seq.into_iter().map(hex_value).collect()),
        );
    }
    if let Some(div) = c.diverging {
        map.insert(
            "diverging".to_string(),
            Value::Array(div.into_iter().map(hex_value).collect()),
        );
    }
    insert_opt_hex(&mut map, "positive", c.positive);
    insert_opt_hex(&mut map, "negative", c.negative);
    insert_opt_hex(&mut map, "neutral", c.neutral);
    Value::Object(map)
}

fn encode_structure(s: StructureColors) -> Value {
    let mut map = Map::new();
    map.insert("surface".to_string(), hex_value(s.surface));
    map.insert("foreground".to_string(), hex_value(s.foreground));
    map.insert("text".to_string(), hex_value(s.text));
    map.insert("quiet".to_string(), hex_value(s.quiet));
    map.insert("line".to_string(), hex_value(s.line));
    map.insert("muted".to_string(), hex_value(s.muted));
    map.insert("glide_bg".to_string(), hex_value(s.glide_bg));
    map.insert("glide_fg".to_string(), hex_value(s.glide_fg));
    Value::Object(map)
}

fn encode_overrides(ov: RoleOverrides) -> Value {
    let mut map = Map::new();
    insert_opt_hex(&mut map, "text", ov.text);
    insert_opt_hex(&mut map, "text_secondary", ov.text_secondary);
    insert_opt_hex(&mut map, "text_muted", ov.text_muted);
    insert_opt_hex(&mut map, "edge", ov.edge);
    insert_opt_hex(&mut map, "border", ov.border);
    insert_opt_hex(&mut map, "focus_ring", ov.focus_ring);
    insert_opt_hex(&mut map, "on_accent", ov.on_accent);
    insert_opt_hex(&mut map, "accent_ink", ov.accent_ink);
    insert_opt_hex(&mut map, "olive_ink", ov.olive_ink);
    insert_opt_hex(&mut map, "danger_ink", ov.danger_ink);
    insert_opt_hex(&mut map, "selection_bg", ov.selection_bg);
    insert_opt_hex(&mut map, "selection_ink", ov.selection_ink);
    insert_opt_hex(&mut map, "selection_edge", ov.selection_edge);
    insert_opt_hex(&mut map, "action_face", ov.action_face);
    insert_opt_hex(&mut map, "action_foreground", ov.action_foreground);
    Value::Object(map)
}

fn insert_opt_hex(map: &mut Map<String, Value>, key: &str, color: Option<Rgb>) {
    if let Some(rgb) = color {
        map.insert(key.to_string(), hex_value(rgb));
    }
}

fn require_string(
    map: &Map<String, Value>,
    field: &'static str,
) -> Result<String, PortableThemeError> {
    match map.get(field) {
        None | Some(Value::Null) => Err(PortableThemeError::MissingField(field)),
        Some(Value::String(text)) => Ok(text.clone()),
        Some(other) => Err(PortableThemeError::InvalidField {
            field,
            reason: format!("expected string, got {other}"),
        }),
    }
}

fn optional_string(
    map: &Map<String, Value>,
    field: &'static str,
) -> Result<Option<String>, PortableThemeError> {
    match map.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(other) => Err(PortableThemeError::InvalidField {
            field,
            reason: format!("expected string, got {other}"),
        }),
    }
}

fn require_object<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<&'a Map<String, Value>, PortableThemeError> {
    match map.get(key) {
        None | Some(Value::Null) => Err(PortableThemeError::MissingField(field)),
        Some(Value::Object(obj)) => Ok(obj),
        Some(other) => Err(PortableThemeError::InvalidField {
            field,
            reason: format!("expected object, got {other}"),
        }),
    }
}

fn parse_hex_value(value: &Value, field: &'static str) -> Result<Rgb, PortableThemeError> {
    match value {
        Value::String(raw) => {
            Rgb::parse_hex(raw).map_err(|_| PortableThemeError::InvalidHexColor {
                field,
                value: raw.clone(),
            })
        }
        other => Err(PortableThemeError::InvalidHexColor {
            field,
            value: other.to_string(),
        }),
    }
}

fn require_hex(
    map: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Rgb, PortableThemeError> {
    match map.get(key) {
        None | Some(Value::Null) => Err(PortableThemeError::MissingField(field)),
        Some(value) => parse_hex_value(value, field),
    }
}

fn optional_hex(
    map: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Option<Rgb>, PortableThemeError> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => parse_hex_value(value, field).map(Some),
    }
}

fn decode_variant(
    root: &Map<String, Value>,
    key: &'static str,
    expected_mode: ThemeMode,
) -> Result<ThemeVariant, PortableThemeError> {
    let prefix = if expected_mode == ThemeMode::Light {
        "light"
    } else {
        "dark"
    };
    let map = require_object(root, key, key)?;
    let id = match map.get("id") {
        Some(Value::String(raw)) => raw.clone(),
        None | Some(Value::Null) => {
            return Err(PortableThemeError::MissingField(if prefix == "light" {
                "light.id"
            } else {
                "dark.id"
            }));
        }
        Some(other) => return Err(PortableThemeError::InvalidVariantId(other.to_string())),
    };
    ThemeId::new(&id).map_err(|_| PortableThemeError::InvalidVariantId(id.clone()))?;

    let name = match map.get("name") {
        Some(Value::String(raw)) => raw.clone(),
        None | Some(Value::Null) => id.clone(),
        Some(other) => {
            return Err(PortableThemeError::InvalidField {
                field: if prefix == "light" {
                    "light.name"
                } else {
                    "dark.name"
                },
                reason: format!("expected string, got {other}"),
            });
        }
    };

    let mode_field = if prefix == "light" {
        "light.mode"
    } else {
        "dark.mode"
    };
    let mode = match map.get("mode") {
        None | Some(Value::Null) => expected_mode,
        Some(Value::String(raw_mode)) => {
            let parsed = ThemeMode::parse(raw_mode)
                .ok_or_else(|| PortableThemeError::InvalidMode(raw_mode.clone()))?;
            if parsed != expected_mode {
                return Err(PortableThemeError::InvalidVariantMode {
                    field: mode_field,
                    expected: expected_mode.as_str(),
                    got: raw_mode.clone(),
                });
            }
            parsed
        }
        Some(other) => return Err(PortableThemeError::InvalidMode(other.to_string())),
    };

    let surfaces_field = if prefix == "light" {
        "light.surfaces"
    } else {
        "dark.surfaces"
    };
    let surfaces_map = require_object(map, "surfaces", surfaces_field)?;
    let surfaces = ThemeSurfaces::new(
        require_hex(
            surfaces_map,
            "canvas",
            if prefix == "light" {
                "light.surfaces.canvas"
            } else {
                "dark.surfaces.canvas"
            },
        )?,
        require_hex(
            surfaces_map,
            "paper",
            if prefix == "light" {
                "light.surfaces.paper"
            } else {
                "dark.surfaces.paper"
            },
        )?,
        require_hex(
            surfaces_map,
            "inset",
            if prefix == "light" {
                "light.surfaces.inset"
            } else {
                "dark.surfaces.inset"
            },
        )?,
    );

    let foreground_seed = require_hex(
        map,
        "foreground_seed",
        if prefix == "light" {
            "light.foreground_seed"
        } else {
            "dark.foreground_seed"
        },
    )?;
    let ink_pole = optional_hex(
        map,
        "ink_pole",
        if prefix == "light" {
            "light.ink_pole"
        } else {
            "dark.ink_pole"
        },
    )?;

    let accents_map = require_object(
        map,
        "accents",
        if prefix == "light" {
            "light.accents"
        } else {
            "dark.accents"
        },
    )?;
    let accents = ThemeAccents::new(
        require_hex(
            accents_map,
            "pink",
            if prefix == "light" {
                "light.accents.pink"
            } else {
                "dark.accents.pink"
            },
        )?,
        require_hex(
            accents_map,
            "olive",
            if prefix == "light" {
                "light.accents.olive"
            } else {
                "dark.accents.olive"
            },
        )?,
        require_hex(
            accents_map,
            "blue",
            if prefix == "light" {
                "light.accents.blue"
            } else {
                "dark.accents.blue"
            },
        )?,
        require_hex(
            accents_map,
            "yellow",
            if prefix == "light" {
                "light.accents.yellow"
            } else {
                "dark.accents.yellow"
            },
        )?,
    );

    let semantics = match map.get("semantics") {
        None | Some(Value::Null) => None,
        Some(Value::Object(sem_map)) => Some(decode_semantics(sem_map)?),
        Some(other) => {
            return Err(PortableThemeError::InvalidField {
                field: if prefix == "light" {
                    "light.semantics"
                } else {
                    "dark.semantics"
                },
                reason: format!("expected object, got {other}"),
            });
        }
    };

    let charts = match map.get("charts") {
        None | Some(Value::Null) => None,
        Some(Value::Object(chart_map)) => Some(decode_charts(chart_map)?),
        Some(other) => {
            return Err(PortableThemeError::InvalidField {
                field: if prefix == "light" {
                    "light.charts"
                } else {
                    "dark.charts"
                },
                reason: format!("expected object, got {other}"),
            });
        }
    };

    let structure = match map.get("structure") {
        None | Some(Value::Null) => None,
        Some(Value::Object(struct_map)) => Some(decode_structure(struct_map)?),
        Some(other) => {
            return Err(PortableThemeError::InvalidField {
                field: if prefix == "light" {
                    "light.structure"
                } else {
                    "dark.structure"
                },
                reason: format!("expected object, got {other}"),
            });
        }
    };

    let scrim = match map.get("scrim") {
        None | Some(Value::Null) => None,
        Some(Value::Object(scrim_map)) => Some(decode_scrim(scrim_map)?),
        Some(other) => {
            return Err(PortableThemeError::InvalidField {
                field: if prefix == "light" {
                    "light.scrim"
                } else {
                    "dark.scrim"
                },
                reason: format!("expected object, got {other}"),
            });
        }
    };

    let overrides = match map.get("overrides") {
        None | Some(Value::Null) => RoleOverrides::default(),
        Some(Value::Object(ov_map)) => decode_overrides(ov_map)?,
        Some(other) => {
            return Err(PortableThemeError::InvalidField {
                field: if prefix == "light" {
                    "light.overrides"
                } else {
                    "dark.overrides"
                },
                reason: format!("expected object, got {other}"),
            });
        }
    };

    Ok(ThemeVariant {
        id,
        name,
        mode,
        surfaces,
        foreground_seed,
        ink_pole,
        accents,
        semantics,
        charts,
        structure,
        scrim,
        overrides,
    })
}

fn decode_semantics(map: &Map<String, Value>) -> Result<SemanticSeeds, PortableThemeError> {
    Ok(SemanticSeeds {
        positive: require_hex(map, "positive", "semantics.positive")?,
        negative: require_hex(map, "negative", "semantics.negative")?,
        negative_fill: require_hex(map, "negative_fill", "semantics.negative_fill")?,
        negative_ink_seed: require_hex(map, "negative_ink_seed", "semantics.negative_ink_seed")?,
        alert_surface: require_hex(map, "alert_surface", "semantics.alert_surface")?,
        warning: require_hex(map, "warning", "semantics.warning")?,
        info: require_hex(map, "info", "semantics.info")?,
        neutral: optional_hex(map, "neutral", "semantics.neutral")?,
    })
}

fn decode_hex_array<const N: usize>(
    map: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Option<[Rgb; N]>, PortableThemeError> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) => {
            if items.len() != N {
                return Err(PortableThemeError::InvalidField {
                    field,
                    reason: format!("expected array of length {N}, got {}", items.len()),
                });
            }
            let mut parsed = Vec::with_capacity(N);
            for item in items {
                parsed.push(parse_hex_value(item, field)?);
            }
            let array: [Rgb; N] =
                parsed
                    .try_into()
                    .map_err(|_| PortableThemeError::InvalidField {
                        field,
                        reason: format!("expected array of length {N}"),
                    })?;
            Ok(Some(array))
        }
        Some(other) => Err(PortableThemeError::InvalidField {
            field,
            reason: format!("expected array of length {N}, got {other}"),
        }),
    }
}

fn decode_charts(map: &Map<String, Value>) -> Result<ChartPaletteSpec, PortableThemeError> {
    let categorical = match map.get("categorical") {
        None | Some(Value::Null) => [None; 5],
        Some(Value::Array(items)) => {
            if items.len() != 5 {
                return Err(PortableThemeError::InvalidField {
                    field: "charts.categorical",
                    reason: format!("expected array of length 5, got {}", items.len()),
                });
            }
            let mut slots = [None; 5];
            for (slot, item) in slots.iter_mut().zip(items.iter()) {
                *slot = match item {
                    Value::Null => None,
                    other => Some(parse_hex_value(other, "charts.categorical")?),
                };
            }
            slots
        }
        Some(other) => {
            return Err(PortableThemeError::InvalidField {
                field: "charts.categorical",
                reason: format!("expected array of length 5, got {other}"),
            });
        }
    };
    Ok(ChartPaletteSpec {
        categorical,
        sequential: decode_hex_array::<5>(map, "sequential", "charts.sequential")?,
        diverging: decode_hex_array::<3>(map, "diverging", "charts.diverging")?,
        positive: optional_hex(map, "positive", "charts.positive")?,
        negative: optional_hex(map, "negative", "charts.negative")?,
        neutral: optional_hex(map, "neutral", "charts.neutral")?,
    })
}

fn decode_structure(map: &Map<String, Value>) -> Result<StructureColors, PortableThemeError> {
    Ok(StructureColors {
        surface: require_hex(map, "surface", "structure.surface")?,
        foreground: require_hex(map, "foreground", "structure.foreground")?,
        text: require_hex(map, "text", "structure.text")?,
        quiet: require_hex(map, "quiet", "structure.quiet")?,
        line: require_hex(map, "line", "structure.line")?,
        muted: require_hex(map, "muted", "structure.muted")?,
        glide_bg: require_hex(map, "glide_bg", "structure.glide_bg")?,
        glide_fg: require_hex(map, "glide_fg", "structure.glide_fg")?,
    })
}

fn decode_scrim(map: &Map<String, Value>) -> Result<Rgba, PortableThemeError> {
    let rgb = require_hex(map, "rgb", "scrim.rgb")?;
    let alpha = match map.get("alpha") {
        Some(Value::Number(num)) => {
            num.as_f64()
                .ok_or_else(|| PortableThemeError::InvalidField {
                    field: "scrim.alpha",
                    reason: "alpha must be a finite number".to_string(),
                })?
        }
        None | Some(Value::Null) => return Err(PortableThemeError::MissingField("scrim.alpha")),
        Some(other) => {
            return Err(PortableThemeError::InvalidField {
                field: "scrim.alpha",
                reason: format!("expected number, got {other}"),
            });
        }
    };
    Rgba::new(rgb, alpha).map_err(|err| PortableThemeError::InvalidField {
        field: "scrim.alpha",
        reason: err.to_string(),
    })
}

fn decode_overrides(map: &Map<String, Value>) -> Result<RoleOverrides, PortableThemeError> {
    Ok(RoleOverrides {
        text: optional_hex(map, "text", "overrides.text")?,
        text_secondary: optional_hex(map, "text_secondary", "overrides.text_secondary")?,
        text_muted: optional_hex(map, "text_muted", "overrides.text_muted")?,
        edge: optional_hex(map, "edge", "overrides.edge")?,
        border: optional_hex(map, "border", "overrides.border")?,
        focus_ring: optional_hex(map, "focus_ring", "overrides.focus_ring")?,
        on_accent: optional_hex(map, "on_accent", "overrides.on_accent")?,
        accent_ink: optional_hex(map, "accent_ink", "overrides.accent_ink")?,
        olive_ink: optional_hex(map, "olive_ink", "overrides.olive_ink")?,
        danger_ink: optional_hex(map, "danger_ink", "overrides.danger_ink")?,
        selection_bg: optional_hex(map, "selection_bg", "overrides.selection_bg")?,
        selection_ink: optional_hex(map, "selection_ink", "overrides.selection_ink")?,
        selection_edge: optional_hex(map, "selection_edge", "overrides.selection_edge")?,
        action_face: optional_hex(map, "action_face", "overrides.action_face")?,
        action_foreground: optional_hex(map, "action_foreground", "overrides.action_foreground")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::presets::{paper_theme, rose_pine_theme};

    #[test]
    fn round_trips_preset_json_and_theme_spec() {
        let mut base = rose_pine_theme();
        base.light.scrim = Some(Rgba::new(Rgb::new(19, 24, 32), 0.45).unwrap());
        base.light.overrides.text = Some(Rgb::new(0x1f, 0x1d, 0x2e));
        let preset = PortableThemePreset::from_theme_spec(
            &base,
            70.0,
            Some(ThemeMode::Dark),
            Density::Compact,
            MotionPolicy::Reduced,
            Some(ControlRadius::Round),
            Some(SurfaceTreatment::Rigid),
        );
        let json_a = preset.to_json();
        let decoded = PortableThemePreset::from_json(&json_a).unwrap();
        assert_eq!(decoded, preset);
        assert_eq!(decoded.to_json(), json_a);

        let spec = decoded.to_theme_spec().unwrap();
        assert_eq!(spec.id, base.id);
        assert_eq!(spec.name, base.name);
        assert_eq!(spec.light, base.light);
        assert_eq!(spec.dark, base.dark);
    }

    #[test]
    fn rejects_malformed_non_object_and_unsupported_version_json() {
        assert!(matches!(
            PortableThemePreset::from_json("{not json"),
            Err(PortableThemeError::InvalidJson(_))
        ));
        assert!(matches!(
            PortableThemePreset::from_json("[]"),
            Err(PortableThemeError::NonObjectPayload)
        ));
        assert!(matches!(
            PortableThemePreset::from_json(r#"{"version":2}"#),
            Err(PortableThemeError::UnsupportedVersion(Some(2)))
        ));
        assert!(matches!(
            PortableThemePreset::from_json(r#"{"id":"paper"}"#),
            Err(PortableThemeError::UnsupportedVersion(None))
        ));
    }

    #[test]
    fn rejects_invalid_hex_contrast_density_motion_surface_and_ids() {
        let base = PortableThemePreset::from_theme_spec(
            &paper_theme(),
            60.0,
            None,
            Density::Standard,
            MotionPolicy::Inherit,
            Some(ControlRadius::Soft),
            Some(SurfaceTreatment::Adaptive),
        );
        let json = base.to_json();

        assert!(matches!(
            PortableThemePreset::from_json(&json.replace(r#""id": "paper""#, r#""id": "BAD ID""#)),
            Err(PortableThemeError::InvalidThemeId(_))
        ));
        assert!(matches!(
            PortableThemePreset::from_json(
                &json.replace(r#""contrast": 60.0"#, r#""contrast": 140.0"#)
            ),
            Err(PortableThemeError::InvalidContrast(_))
        ));
        assert!(matches!(
            PortableThemePreset::from_json(
                &json.replace(r#""contrast": 60.0"#, r#""contrast": "high""#)
            ),
            Err(PortableThemeError::InvalidContrast(_))
        ));
        assert!(matches!(
            PortableThemePreset::from_json(
                &json.replace(r#""density": "standard""#, r#""density": "tiny""#)
            ),
            Err(PortableThemeError::InvalidDensity(_))
        ));
        assert!(matches!(
            PortableThemePreset::from_json(
                &json.replace(r#""motion": "inherit""#, r#""motion": "bounce""#)
            ),
            Err(PortableThemeError::InvalidMotionPolicy(_))
        ));
        assert!(matches!(
            PortableThemePreset::from_json(
                &json.replace(r#""radius": "soft""#, r#""radius": "oval""#)
            ),
            Err(PortableThemeError::InvalidSurface(_))
        ));
        assert!(matches!(
            PortableThemePreset::from_json(
                &json.replace(r#""treatment": "adaptive""#, r#""treatment": "glass""#)
            ),
            Err(PortableThemeError::InvalidSurface(_))
        ));

        let bad_hex = json.replace(
            &format!("\"{}\"", base.light.surfaces.canvas.to_hex()),
            "\"#12zz56\"",
        );
        assert!(matches!(
            PortableThemePreset::from_json(&bad_hex),
            Err(PortableThemeError::InvalidHexColor { .. })
        ));
        assert!(matches!(
            PortableThemePreset::from_json(
                &json.replace(r#""mode": "light""#, r#""mode": "dark""#)
            ),
            Err(PortableThemeError::InvalidVariantMode {
                field: "light.mode",
                ..
            })
        ));
        let mut with_scrim = rose_pine_theme();
        with_scrim.light.scrim = Some(Rgba::new(Rgb::BLACK, 0.5).unwrap());
        let scrim_json = PortableThemePreset::from_theme_spec(
            &with_scrim,
            60.0,
            None,
            Density::Standard,
            MotionPolicy::Inherit,
            None,
            None,
        )
        .to_json();
        assert!(matches!(
            PortableThemePreset::from_json(
                &scrim_json.replace(r#""alpha": 0.5"#, r#""alpha": 1.5"#)
            ),
            Err(PortableThemeError::InvalidField {
                field: "scrim.alpha",
                ..
            })
        ));
    }

    #[test]
    fn rejects_unsafe_low_contrast_theme_on_to_theme_spec() {
        let mut spec = paper_theme();
        spec.light.overrides.text = Some(spec.light.surfaces.paper);
        let preset = PortableThemePreset::from_theme_spec(
            &spec,
            60.0,
            Some(ThemeMode::Light),
            Density::Standard,
            MotionPolicy::Inherit,
            None,
            None,
        );
        let decoded = PortableThemePreset::from_json(&preset.to_json()).unwrap();
        assert!(matches!(
            decoded.to_theme_spec(),
            Err(PortableThemeError::Theme(_))
        ));
    }

    #[test]
    fn builds_presentation_preset_from_axes() {
        let preset = PortableThemePreset::from_theme_spec(
            &paper_theme(),
            60.0,
            None,
            Density::Compact,
            MotionPolicy::Subtle,
            Some(ControlRadius::Pill),
            Some(SurfaceTreatment::Rigid),
        );
        let presentation = preset.to_presentation_preset();
        assert_eq!(presentation.density, Some(Density::Compact));
        assert_eq!(presentation.motion, Some(MotionPolicy::Subtle));
        assert_eq!(
            presentation.surface,
            Some(SurfaceStyle::from(ControlRadius::Pill).rigid())
        );

        let rigid_only = PortableThemePreset::from_theme_spec(
            &paper_theme(),
            60.0,
            None,
            Density::Standard,
            MotionPolicy::Inherit,
            None,
            Some(SurfaceTreatment::Rigid),
        );
        assert_eq!(
            rigid_only.to_presentation_preset().surface,
            Some(SurfaceStyle::soft().rigid())
        );
    }

    #[test]
    fn export_theme_css_is_deterministic_and_sorted() {
        let spec = paper_theme();
        let css_a = export_theme_css(&spec, 60.0).unwrap();
        let css_b = export_theme_css(&spec, 60.0).unwrap();
        assert_eq!(css_a, css_b);
        assert!(css_a.contains("[data-theme=\"paper\"][data-mode=\"light\"] {"));
        assert!(css_a.contains("[data-theme=\"paper\"][data-mode=\"dark\"] {"));

        let light_block = css_a.split("\n\n").next().unwrap();
        let keys: Vec<&str> = light_block
            .lines()
            .filter_map(|line| {
                line.trim()
                    .strip_prefix("--")
                    .map(|rest| rest.split(':').next().unwrap())
            })
            .collect();
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        assert!(!keys.is_empty());
        assert_eq!(keys, sorted);
    }
}
