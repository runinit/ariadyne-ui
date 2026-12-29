//! Compact versioned theme preference persistence with legacy `cojeev-appearance` migration.
//!
//! Only small user choices (variant IDs by mode, contrast, optional mode preference, density, and
//! motion policy) are stored; resolved token maps are never persisted.

use super::{
    presentation::{Density, MotionPolicy},
    spec::is_valid_id,
};
use crate::motion::theme_transition::ThemeMode;
use dioxus::prelude::Callback;
use std::{error::Error, fmt};

/// Current schema version for serialized [`ThemePreferences`].
pub const THEME_PREFERENCES_VERSION: u32 = 1;
/// Primary `localStorage` key used by [`ThemeStorage::BrowserLocal`].
pub const THEME_STORAGE_KEY: &str = "ariadyne-theme";
/// Legacy `localStorage` key migrated automatically on read.
pub const LEGACY_APPEARANCE_STORAGE_KEY: &str = "cojeev-appearance";

/// Validation error returned when decoding stored [`ThemePreferences`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StorageError {
    /// Input was not valid JSON object markup.
    InvalidJson,
    /// Schema version did not match [`THEME_PREFERENCES_VERSION`].
    UnsupportedVersion(Option<u64>),
    /// Missing or invalid variant identifier.
    InvalidVariantId(String),
    /// Contrast value was missing or non-finite.
    InvalidContrast,
    /// Mode value was neither `"light"` nor `"dark"`.
    InvalidMode(String),
    /// Density value was missing, non-string, or unknown.
    InvalidDensity(String),
    /// Motion policy value was missing, non-string, or unknown.
    InvalidMotionPolicy(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson => f.write_str("theme preferences must be a JSON object"),
            Self::UnsupportedVersion(v) => {
                write!(f, "unsupported theme preferences version: {v:?}")
            }
            Self::InvalidVariantId(id) => write!(f, "invalid variant id {id:?}"),
            Self::InvalidContrast => f.write_str("theme contrast must be a finite number"),
            Self::InvalidMode(mode) => write!(f, "invalid theme mode {mode:?}"),
            Self::InvalidDensity(density) => write!(f, "invalid theme density {density:?}"),
            Self::InvalidMotionPolicy(motion) => {
                write!(f, "invalid motion policy {motion:?}")
            }
        }
    }
}

impl Error for StorageError {}

/// Compact versioned user theme choices (never stores resolved CSS custom properties).
#[derive(Clone, Debug, PartialEq)]
pub struct ThemePreferences {
    /// Schema version (`THEME_PREFERENCES_VERSION`).
    pub version: u32,
    /// Preferred variant ID when active mode is light.
    pub light_variant: String,
    /// Preferred variant ID when active mode is dark.
    pub dark_variant: String,
    /// Preferred contrast level in `0.0..=100.0`.
    pub contrast: f64,
    /// Optional explicit colour mode override.
    pub mode: Option<ThemeMode>,
    /// Layout density preference.
    pub density: Density,
    /// Motion policy preference.
    pub motion: MotionPolicy,
}

impl Default for ThemePreferences {
    fn default() -> Self {
        Self {
            version: THEME_PREFERENCES_VERSION,
            light_variant: "paper-light".to_string(),
            dark_variant: "paper-dark".to_string(),
            contrast: 60.0,
            mode: None,
            density: Density::Standard,
            motion: MotionPolicy::Inherit,
        }
    }
}

impl ThemePreferences {
    /// Builds default preferences targeting a named built-in or custom theme id.
    #[must_use]
    pub fn for_theme(theme_id: &str, contrast: f64) -> Self {
        let clamped = if contrast.is_finite() {
            contrast.clamp(0.0, 100.0)
        } else {
            60.0
        };
        let (light_variant, dark_variant) = match theme_id {
            "rose-pine" => ("rose-pine-dawn".to_string(), "rose-pine-main".to_string()),
            "rose-pine-moon" => ("rose-pine-dawn".to_string(), "rose-pine-moon".to_string()),
            other => (format!("{other}-light"), format!("{other}-dark")),
        };
        Self {
            version: THEME_PREFERENCES_VERSION,
            light_variant,
            dark_variant,
            contrast: clamped,
            mode: None,
            density: Density::Standard,
            motion: MotionPolicy::Inherit,
        }
    }

    /// Returns the selected variant ID for `mode`.
    #[must_use]
    pub fn variant_id(&self, mode: ThemeMode) -> &str {
        match mode {
            ThemeMode::Light => &self.light_variant,
            ThemeMode::Dark => &self.dark_variant,
        }
    }

    /// Infers the owning theme family ID from the stored light/dark variant pair.
    #[must_use]
    pub fn theme_id(&self) -> String {
        if self.dark_variant == "rose-pine-moon" {
            return "rose-pine-moon".to_string();
        }
        if self.dark_variant == "rose-pine-main" || self.light_variant == "rose-pine-dawn" {
            return "rose-pine".to_string();
        }
        if let Some(stem) = self.light_variant.strip_suffix("-light") {
            return stem.to_string();
        }
        if let Some(stem) = self.dark_variant.strip_suffix("-dark") {
            return stem.to_string();
        }
        self.light_variant.clone()
    }

    /// Serializes compact versioned JSON without any resolved CSS token map.
    #[must_use]
    pub fn to_json(&self) -> String {
        let contrast = if self.contrast.is_finite() {
            self.contrast.clamp(0.0, 100.0)
        } else {
            60.0
        };
        let mut map = serde_json::Map::new();
        map.insert(
            "v".to_string(),
            serde_json::json!(THEME_PREFERENCES_VERSION),
        );
        map.insert("light".to_string(), serde_json::json!(self.light_variant));
        map.insert("dark".to_string(), serde_json::json!(self.dark_variant));
        map.insert("contrast".to_string(), serde_json::json!(contrast));
        if let Some(mode) = self.mode {
            map.insert("mode".to_string(), serde_json::json!(mode.as_str()));
        }
        if self.density != Density::Standard {
            map.insert(
                "density".to_string(),
                serde_json::json!(self.density.as_str()),
            );
        }
        if self.motion != MotionPolicy::Inherit {
            map.insert(
                "motion".to_string(),
                serde_json::json!(self.motion.as_str()),
            );
        }
        serde_json::Value::Object(map).to_string()
    }

    /// Decodes strict v1 JSON preferences.
    pub fn from_json(raw: &str) -> Result<Self, StorageError> {
        let value = serde_json::from_str::<serde_json::Value>(raw)
            .map_err(|_| StorageError::InvalidJson)?;
        let map = value.as_object().ok_or(StorageError::InvalidJson)?;
        let version = map.get("v").and_then(serde_json::Value::as_u64);
        if version != Some(u64::from(THEME_PREFERENCES_VERSION)) {
            return Err(StorageError::UnsupportedVersion(version));
        }
        let light = map
            .get("light")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| StorageError::InvalidVariantId(String::new()))?;
        if !is_valid_id(light) {
            return Err(StorageError::InvalidVariantId(light.to_string()));
        }
        let dark = map
            .get("dark")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| StorageError::InvalidVariantId(String::new()))?;
        if !is_valid_id(dark) {
            return Err(StorageError::InvalidVariantId(dark.to_string()));
        }
        let contrast = map
            .get("contrast")
            .and_then(serde_json::Value::as_f64)
            .filter(|v| v.is_finite())
            .ok_or(StorageError::InvalidContrast)?
            .clamp(0.0, 100.0);
        let mode = match map.get("mode") {
            None | Some(serde_json::Value::Null) => None,
            Some(serde_json::Value::String(raw_mode)) => Some(
                ThemeMode::parse(raw_mode)
                    .ok_or_else(|| StorageError::InvalidMode(raw_mode.clone()))?,
            ),
            Some(other) => return Err(StorageError::InvalidMode(other.to_string())),
        };
        let density = match map.get("density") {
            None | Some(serde_json::Value::Null) => Density::Standard,
            Some(serde_json::Value::String(raw_density)) => Density::parse(raw_density)
                .ok_or_else(|| StorageError::InvalidDensity(raw_density.clone()))?,
            Some(other) => return Err(StorageError::InvalidDensity(other.to_string())),
        };
        let motion = match map.get("motion") {
            None | Some(serde_json::Value::Null) => MotionPolicy::Inherit,
            Some(serde_json::Value::String(raw_motion)) => MotionPolicy::parse(raw_motion)
                .ok_or_else(|| StorageError::InvalidMotionPolicy(raw_motion.clone()))?,
            Some(other) => return Err(StorageError::InvalidMotionPolicy(other.to_string())),
        };
        Ok(Self {
            version: THEME_PREFERENCES_VERSION,
            light_variant: light.to_string(),
            dark_variant: dark.to_string(),
            contrast,
            mode,
            density,
            motion,
        })
    }

    /// Migrates legacy `cojeev-appearance` JSON (`{"palette":"tide","contrast":80}`).
    #[must_use]
    pub fn from_legacy_json(raw: &str) -> Option<Self> {
        let value = serde_json::from_str::<serde_json::Value>(raw).ok()?;
        let map = value.as_object()?;
        let palette = map.get("palette").and_then(serde_json::Value::as_str)?;
        let known = matches!(
            palette,
            "paper" | "tide" | "grove" | "clay" | "orchid" | "graphite"
        );
        let id = if known { palette } else { "paper" };
        let contrast = map
            .get("contrast")
            .and_then(serde_json::Value::as_f64)
            .filter(|v| v.is_finite())
            .unwrap_or(60.0)
            .clamp(0.0, 100.0);
        Some(Self::for_theme(id, contrast))
    }
}

/// Storage backend policy for [`AppearanceProvider`](crate::ui::AppearanceProvider) and [`ThemeScope`](super::ThemeScope).
#[derive(Clone, Default, PartialEq)]
pub enum ThemeStorage {
    /// Persist compact v1 preferences under `localStorage["ariadyne-theme"]`, migrating legacy keys.
    #[default]
    BrowserLocal,
    /// Persist compact v1 preferences under a caller-chosen `localStorage` key.
    CustomKey(String),
    /// Disable automatic persistence (opt-out).
    None,
    /// Delegate persistence to caller-supplied load/save callbacks.
    Caller {
        /// Loads initial saved preferences after mount.
        load: Callback<(), Option<ThemePreferences>>,
        /// Persists updated preferences.
        save: Callback<ThemePreferences>,
    },
}

impl fmt::Debug for ThemeStorage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BrowserLocal => f.write_str("ThemeStorage::BrowserLocal"),
            Self::CustomKey(key) => f.debug_tuple("ThemeStorage::CustomKey").field(key).finish(),
            Self::None => f.write_str("ThemeStorage::None"),
            Self::Caller { .. } => f.write_str("ThemeStorage::Caller { .. }"),
        }
    }
}

/// Loads saved [`ThemePreferences`] according to `storage` (migrating legacy `cojeev-appearance` on read).
pub fn load_browser_preferences(storage: &ThemeStorage) -> Option<ThemePreferences> {
    match storage {
        ThemeStorage::None => None,
        ThemeStorage::Caller { load, .. } => load.call(()),
        ThemeStorage::BrowserLocal | ThemeStorage::CustomKey(_) => {
            #[cfg(target_arch = "wasm32")]
            {
                let key = match storage {
                    ThemeStorage::CustomKey(k) => k.as_str(),
                    _ => THEME_STORAGE_KEY,
                };
                let ls = web_sys::window()?.local_storage().ok().flatten()?;
                if let Some(raw) = ls.get_item(key).ok().flatten()
                    && let Ok(parsed) = ThemePreferences::from_json(&raw)
                {
                    return Some(parsed);
                }
                if matches!(storage, ThemeStorage::BrowserLocal)
                    && let Some(legacy_raw) =
                        ls.get_item(LEGACY_APPEARANCE_STORAGE_KEY).ok().flatten()
                    && let Some(migrated) = ThemePreferences::from_legacy_json(&legacy_raw)
                {
                    let _ = ls.set_item(THEME_STORAGE_KEY, &migrated.to_json());
                    return Some(migrated);
                }
                None
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                None
            }
        }
    }
}

/// Saves compact [`ThemePreferences`] according to `storage`.
pub fn save_browser_preferences(storage: &ThemeStorage, prefs: &ThemePreferences) {
    match storage {
        ThemeStorage::None => {}
        ThemeStorage::Caller { save, .. } => save.call(prefs.clone()),
        ThemeStorage::BrowserLocal | ThemeStorage::CustomKey(_) => {
            #[cfg(target_arch = "wasm32")]
            {
                let key = match storage {
                    ThemeStorage::CustomKey(k) => k.as_str(),
                    _ => THEME_STORAGE_KEY,
                };
                if let Some(ls) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
                    let _ = ls.set_item(key, &prefs.to_json());
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = prefs;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_compact_v1_json_without_resolved_tokens() {
        let prefs = ThemePreferences {
            version: THEME_PREFERENCES_VERSION,
            light_variant: "rose-pine-dawn".to_string(),
            dark_variant: "rose-pine-moon".to_string(),
            contrast: 75.0,
            mode: Some(ThemeMode::Dark),
            density: Density::Compact,
            motion: MotionPolicy::Reduced,
        };
        let encoded = prefs.to_json();
        assert!(!encoded.contains("--v-"));
        assert!(!encoded.contains("--chart-"));
        assert_eq!(ThemePreferences::from_json(&encoded), Ok(prefs.clone()));
        assert_eq!(prefs.theme_id(), "rose-pine-moon");
        assert!(encoded.contains(r#""density":"compact""#));
        assert!(encoded.contains(r#""motion":"reduced""#));
    }

    #[test]
    fn default_axes_omit_density_and_motion_from_json() {
        let prefs = ThemePreferences::default();
        let encoded = prefs.to_json();
        assert!(!encoded.contains("density"));
        assert!(!encoded.contains("motion"));
        assert_eq!(ThemePreferences::from_json(&encoded), Ok(prefs));

        let legacy = r#"{"v":1,"light":"paper-light","dark":"paper-dark","contrast":60}"#;
        assert_eq!(
            ThemePreferences::from_json(legacy),
            Ok(ThemePreferences::default())
        );
        let nulls = r#"{"v":1,"light":"paper-light","dark":"paper-dark","contrast":60,"density":null,"motion":null}"#;
        assert_eq!(
            ThemePreferences::from_json(nulls),
            Ok(ThemePreferences::default())
        );
    }

    #[test]
    fn rejects_invalid_density_and_motion_values() {
        let base = |extra: &str| {
            format!(r#"{{"v":1,"light":"paper-light","dark":"paper-dark","contrast":60,{extra}}}"#)
        };
        assert_eq!(
            ThemePreferences::from_json(&base(r#""density":"dense""#)),
            Err(StorageError::InvalidDensity("dense".into()))
        );
        assert_eq!(
            ThemePreferences::from_json(&base(r#""density":2"#)),
            Err(StorageError::InvalidDensity("2".into()))
        );
        assert_eq!(
            ThemePreferences::from_json(&base(r#""motion":"wild""#)),
            Err(StorageError::InvalidMotionPolicy("wild".into()))
        );
        assert_eq!(
            ThemePreferences::from_json(&base(r#""motion":true"#)),
            Err(StorageError::InvalidMotionPolicy("true".into()))
        );
    }

    #[test]
    fn rejects_unsupported_versions_and_malformed_preferences() {
        for bad in [
            "not json",
            "[]",
            r#"{"v":2,"light":"paper-light","dark":"paper-dark","contrast":60}"#,
            r#"{"light":"paper-light","dark":"paper-dark","contrast":60}"#,
            r#"{"v":1,"light":"BAD ID","dark":"paper-dark","contrast":60}"#,
            r#"{"v":1,"light":"paper-light","dark":"","contrast":60}"#,
            r#"{"v":1,"light":"paper-light","dark":"paper-dark","contrast":"high"}"#,
            r#"{"v":1,"light":"paper-light","dark":"paper-dark","contrast":60,"mode":"sepia"}"#,
        ] {
            assert!(
                ThemePreferences::from_json(bad).is_err(),
                "expected error for {bad}"
            );
        }
    }

    #[test]
    fn migrates_legacy_cojeev_appearance_payload() {
        let migrated =
            ThemePreferences::from_legacy_json(r#"{"palette":"tide","contrast":80}"#).unwrap();
        assert_eq!(migrated.version, 1);
        assert_eq!(migrated.light_variant, "tide-light");
        assert_eq!(migrated.dark_variant, "tide-dark");
        assert_eq!(migrated.contrast, 80.0);

        let fallback =
            ThemePreferences::from_legacy_json(r#"{"palette":"unknown","contrast":-20}"#).unwrap();
        assert_eq!(fallback.light_variant, "paper-light");
        assert_eq!(fallback.contrast, 0.0);
    }
}
