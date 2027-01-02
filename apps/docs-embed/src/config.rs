//! Shared wire format for the static URL and subsequent messages.
use ariadyne_ui::{
    theme::{
        ChartPaletteSpec, ColorParseError, Density, MotionPolicy, Rgb, RoleOverrides, ThemeAccents,
        ThemeMode, ThemePreferences, ThemeSpec, ThemeSurfaces, ThemeVariant, grove_theme,
    },
    ui::ControlRadius,
};

/// Shared application-provided custom [`ThemeSpec`] showcased on `/workflows` and registered in
/// `docs-embed` so live `PreviewPresentation` messages resolve identically across host and chart.
#[allow(dead_code)] // Used by both docs host workflows and docs-embed root provider.
pub(crate) fn workflow_custom_theme() -> ThemeSpec {
    let parsed = (|| -> Result<ThemeSpec, ColorParseError> {
        let accents = ThemeAccents {
            pink: Rgb::parse_hex("#c86f58")?,
            olive: Rgb::parse_hex("#6d9165")?,
            blue: Rgb::parse_hex("#527f96")?,
            yellow: Rgb::parse_hex("#cf9f44")?,
        };
        let charts = ChartPaletteSpec {
            categorical: [
                Some(Rgb::parse_hex("#c86f58")?),
                Some(Rgb::parse_hex("#527f96")?),
                Some(Rgb::parse_hex("#6d9165")?),
                Some(Rgb::parse_hex("#cf9f44")?),
                Some(Rgb::parse_hex("#8c6b9c")?),
            ],
            sequential: None,
            diverging: None,
            positive: Some(Rgb::parse_hex("#6d9165")?),
            negative: Some(Rgb::parse_hex("#c86f58")?),
            neutral: None,
        };
        Ok(ThemeSpec {
            id: "atelier-custom".to_string(),
            name: "Atelier (custom)".to_string(),
            description: "Warm terracotta and slate custom ThemeSpec for reference workflows"
                .to_string(),
            attribution: None,
            light: ThemeVariant {
                id: "atelier-custom-light".to_string(),
                name: "Atelier Light".to_string(),
                mode: ThemeMode::Light,
                surfaces: ThemeSurfaces {
                    canvas: Rgb::parse_hex("#f6f2ec")?,
                    paper: Rgb::parse_hex("#fffdf9")?,
                    inset: Rgb::parse_hex("#ebe3d7")?,
                },
                foreground_seed: Rgb::parse_hex("#575049")?,
                ink_pole: None,
                accents,
                semantics: None,
                charts: Some(charts),
                structure: None,
                scrim: None,
                overrides: RoleOverrides::default(),
            },
            dark: ThemeVariant {
                id: "atelier-custom-dark".to_string(),
                name: "Atelier Dark".to_string(),
                mode: ThemeMode::Dark,
                surfaces: ThemeSurfaces {
                    canvas: Rgb::parse_hex("#191614")?,
                    paper: Rgb::parse_hex("#24201d")?,
                    inset: Rgb::parse_hex("#302a26")?,
                },
                foreground_seed: Rgb::parse_hex("#a59c92")?,
                ink_pole: None,
                accents,
                semantics: None,
                charts: Some(charts),
                structure: None,
                scrim: None,
                overrides: RoleOverrides::default(),
            },
            extra_variants: Vec::new(),
        })
    })();
    parsed.unwrap_or_else(|_| grove_theme())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct EmbedConfig {
    pub name: String,
    pub variant: String,
    pub size: String,
    pub radius: Option<ControlRadius>,
    pub tone: String,
    pub appearance: String,
    pub secondary: String,
    pub revision: u32,
    pub compact: bool,
    pub widget: Option<String>,
}

impl EmbedConfig {
    #[allow(dead_code)] // Only the host encodes outgoing configuration outside tests.
    pub fn query(&self) -> String {
        let mut pairs = vec![];
        for (key, value) in [
            ("name", self.name.as_str()),
            ("widget", self.widget.as_deref().unwrap_or_default()),
            ("variant", &self.variant),
            ("size", &self.size),
            ("tone", &self.tone),
            ("appearance", &self.appearance),
            ("secondary", &self.secondary),
            (
                "radius",
                match self.radius {
                    Some(ControlRadius::Square) => "square",
                    Some(ControlRadius::Soft) => "soft",
                    Some(ControlRadius::Round) => "round",
                    Some(ControlRadius::Pill) => "pill",
                    None => "",
                },
            ),
        ] {
            if !value.is_empty() {
                let mut pair = format!("{key}=");
                for b in value.bytes() {
                    if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                        pair.push(char::from(b));
                    } else {
                        use std::fmt::Write;
                        let _ = write!(pair, "%{b:02X}");
                    }
                }
                pairs.push(pair);
            }
        }
        pairs.push(format!("revision={}", self.revision));
        pairs.push(format!("compact={}", self.compact));
        pairs.join("&")
    }

    pub fn parse(query: &str) -> (Self, Option<String>) {
        let mut cfg = Self::default();
        let mut mode = None;
        for pair in query.trim_start_matches('?').split('&') {
            let Some((key, raw)) = pair.split_once('=') else {
                continue;
            };
            let Some(value) = decode(raw) else { continue };
            match key {
                "name" => cfg.name = value,
                "widget" => cfg.widget = Some(value),
                "variant" => cfg.variant = value,
                "size" => cfg.size = value,
                "tone" => cfg.tone = value,
                "appearance" => cfg.appearance = value,
                "secondary" => cfg.secondary = value,
                "revision" => cfg.revision = value.parse().unwrap_or_default(),
                "compact" => cfg.compact = value == "true",
                "radius" => {
                    cfg.radius = match value.as_str() {
                        "square" => Some(ControlRadius::Square),
                        "soft" => Some(ControlRadius::Soft),
                        "round" => Some(ControlRadius::Round),
                        "pill" => Some(ControlRadius::Pill),
                        _ => None,
                    }
                }
                "mode" if matches!(value.as_str(), "light" | "dark") => mode = Some(value),
                _ => {}
            }
        }
        (cfg, mode)
    }
}

fn decode(raw: &str) -> Option<String> {
    let mut bytes = raw.bytes();
    let mut result = Vec::new();
    while let Some(b) = bytes.next() {
        result.push(match b {
            b'+' => b' ',
            b'%' => {
                let hi = char::from(bytes.next()?).to_digit(16)?;
                let lo = char::from(bytes.next()?).to_digit(16)?;
                (hi * 16 + lo) as u8
            }
            _ => b,
        });
    }
    String::from_utf8(result).ok()
}

// Both binaries include this module. The initial URL also works without a parent.
// Request IDs track every edit. Only route changes advance the demo's key.
pub(crate) const LISTENING: &str = "ariadyne-embed-listening";
const CONFIG: &str = "ariadyne-embed-config:";
const MOUNTED: &str = "ariadyne-embed-mounted:";
const HEIGHT: &str = "ariadyne-embed-height:";

#[allow(dead_code)] // Host encoder
pub(crate) fn configure(id: u32, route: u32, query: &str, mode: &str) -> String {
    format!("{CONFIG}{id}:{route}:{query}&mode={mode}")
}

pub(crate) type Request = (u32, u32, EmbedConfig, String);

pub(crate) fn parse_config(data: &str) -> Option<Request> {
    let (id, rest) = data.strip_prefix(CONFIG)?.split_once(':')?;
    let (route, query) = rest.split_once(':')?;
    let id = id.parse().ok()?;
    let (config, mode) = EmbedConfig::parse(query);
    if id == 0 || (config.name.is_empty() && config.widget.is_none()) {
        return None;
    }
    Some((id, route.parse().ok()?, config, mode?))
}

pub(crate) fn mounted(id: u32, height: u32) -> String {
    format!("{MOUNTED}{id}:{height}")
}

pub(crate) fn resize(id: u32, height: u32) -> String {
    format!("{HEIGHT}{id}:{height}")
}

#[allow(dead_code)] // Host decoder
pub(crate) fn parse_reply(data: &str) -> Option<(u32, u32, bool)> {
    let (payload, mounted) = match data.strip_prefix(MOUNTED) {
        Some(s) => (s, true),
        None => (data.strip_prefix(HEIGHT)?, false),
    };
    let (id, height) = payload.split_once(':')?;
    let id = id.parse().ok()?;
    let height = height.parse().ok()?;
    (id != 0 && (mounted || height != 0)).then_some((id, height, mounted))
}

/// Wire schema version for live preview presentation updates.
pub(crate) const PRESENTATION_VERSION: u32 = 1;
/// Message prefix distinguishing presentation updates from demo configuration handoffs.
pub(crate) const PRESENTATION_PREFIX: &str = "ariadyne-embed-presentation:";

/// Compact, versioned presentation payload sent from the docs host to `docs-embed` without
/// remounting or resetting live demos.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PreviewPresentation {
    /// Wire schema version ([`PRESENTATION_VERSION`]).
    pub version: u32,
    /// Effective light/dark mode for the preview frame.
    pub mode: ThemeMode,
    /// Active light variant identifier (`[a-z0-9-_]+`).
    pub light_variant: String,
    /// Active dark variant identifier (`[a-z0-9-_]+`).
    pub dark_variant: String,
    /// Reading contrast level in `0.0..=100.0`.
    pub contrast: f64,
    /// Layout density for the preview frame.
    pub density: Density,
    /// Motion policy for the preview frame.
    pub motion: MotionPolicy,
}

impl PreviewPresentation {
    /// Converts this validated wire message into compact [`ThemePreferences`].
    #[allow(dead_code)] // Only the embed binary consumes received presentation updates.
    pub(crate) fn to_preferences(&self) -> ThemePreferences {
        let contrast = if self.contrast.is_finite() {
            self.contrast.clamp(0.0, 100.0)
        } else {
            60.0
        };
        ThemePreferences {
            version: self.version,
            light_variant: self.light_variant.clone(),
            dark_variant: self.dark_variant.clone(),
            contrast,
            mode: Some(self.mode),
            density: self.density,
            motion: self.motion,
        }
    }
}

fn is_valid_variant_id(raw: &str) -> bool {
    !raw.is_empty()
        && raw
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// Encodes a [`PreviewPresentation`] as a prefixed, compact v1 JSON message.
#[allow(dead_code)] // Host encoder
pub(crate) fn encode_presentation(p: &PreviewPresentation) -> String {
    let contrast = if p.contrast.is_finite() {
        p.contrast.clamp(0.0, 100.0)
    } else {
        60.0
    };
    let contrast = if contrast == 0.0 { 0.0 } else { contrast };
    let contrast_json = if contrast.fract() == 0.0 {
        serde_json::json!(contrast as i64)
    } else {
        serde_json::json!(contrast)
    };
    let mut payload = serde_json::json!({
        "v": PRESENTATION_VERSION,
        "mode": p.mode.as_str(),
        "light": p.light_variant,
        "dark": p.dark_variant,
        "contrast": contrast_json,
    });
    if p.density != Density::Standard {
        payload["density"] = serde_json::json!(p.density.as_str());
    }
    if p.motion != MotionPolicy::Inherit {
        payload["motion"] = serde_json::json!(p.motion.as_str());
    }
    format!("{PRESENTATION_PREFIX}{payload}")
}

/// Strictly decodes and validates a prefixed v1 [`PreviewPresentation`] message.
#[allow(dead_code)] // Embed decoder
pub(crate) fn parse_presentation(raw: &str) -> Option<PreviewPresentation> {
    let json = raw.strip_prefix(PRESENTATION_PREFIX)?;
    let value = serde_json::from_str::<serde_json::Value>(json).ok()?;
    let map = value.as_object()?;
    let version = map.get("v").and_then(serde_json::Value::as_u64)?;
    if version != u64::from(PRESENTATION_VERSION) {
        return None;
    }
    let mode = ThemeMode::parse(map.get("mode").and_then(serde_json::Value::as_str)?)?;
    let light_variant = map.get("light").and_then(serde_json::Value::as_str)?;
    if !is_valid_variant_id(light_variant) {
        return None;
    }
    let dark_variant = map.get("dark").and_then(serde_json::Value::as_str)?;
    if !is_valid_variant_id(dark_variant) {
        return None;
    }
    let contrast = map
        .get("contrast")
        .and_then(serde_json::Value::as_f64)
        .filter(|v| v.is_finite() && (0.0..=100.0).contains(v))?;
    let contrast = if contrast == 0.0 { 0.0 } else { contrast };
    let density = match map.get("density") {
        None => Density::Standard,
        Some(serde_json::Value::String(raw)) => Density::parse(raw)?,
        Some(_) => return None,
    };
    let motion = match map.get("motion") {
        None => MotionPolicy::Inherit,
        Some(serde_json::Value::String(raw)) => MotionPolicy::parse(raw)?,
        Some(_) => return None,
    };
    Some(PreviewPresentation {
        version: PRESENTATION_VERSION,
        mode,
        light_variant: light_variant.to_string(),
        dark_variant: dark_variant.to_string(),
        contrast,
        density,
        motion,
    })
}

#[cfg(test)]
mod protocol_tests {
    use super::*;

    #[test]
    fn handoff_distinguishes_demo_lifetime_from_request_order() {
        let config = EmbedConfig {
            name: "organism-composition".into(),
            variant: "a:b & c".into(),
            ..Default::default()
        };
        let data = configure(7, 2, &config.query(), "dark");
        assert_eq!(parse_config(&data), Some((7, 2, config, "dark".into())));
        assert_eq!(parse_reply(&mounted(7, 502)), Some((7, 502, true)));
        assert_eq!(parse_reply(&mounted(7, 0)), Some((7, 0, true)));
        assert_eq!(parse_reply(&resize(7, 504)), Some((7, 504, false)));
    }

    #[test]
    fn invalid_or_uncorrelated_messages_cannot_signal_readiness() {
        for data in [
            LISTENING,
            "ariadyne-embed-ready",
            "ariadyne-embed-height:502",
            "ariadyne-embed-height:1:0",
            "ariadyne-embed-mounted:0:0",
            "ariadyne-embed-mounted:0:502",
            "ariadyne-embed-height:1:9999999999",
            "ariadyne-embed-height:1:502:1",
        ] {
            assert_eq!(parse_reply(data), None);
        }
        for data in [
            "ariadyne-embed-config:name=x",
            "ariadyne-embed-config:1:0:name=x",
            "ariadyne-embed-config:1:0:mode=light",
            "ariadyne-embed-config:0:0:name=x&mode=light",
        ] {
            assert_eq!(parse_config(data), None);
        }
    }

    #[test]
    fn presentation_round_trips_and_converts_to_preferences() {
        let light = PreviewPresentation {
            version: PRESENTATION_VERSION,
            mode: ThemeMode::Light,
            light_variant: "rose-pine-dawn".into(),
            dark_variant: "rose-pine-main".into(),
            contrast: 60.0,
            density: Density::Standard,
            motion: MotionPolicy::Inherit,
        };
        let encoded_light = encode_presentation(&light);
        assert!(encoded_light.starts_with(PRESENTATION_PREFIX));
        assert!(encoded_light.contains("\"contrast\":60"));
        assert!(!encoded_light.contains("--v-"));
        assert_eq!(parse_presentation(&encoded_light), Some(light.clone()));
        assert_eq!(
            light.to_preferences(),
            ThemePreferences {
                version: PRESENTATION_VERSION,
                light_variant: "rose-pine-dawn".into(),
                dark_variant: "rose-pine-main".into(),
                contrast: 60.0,
                mode: Some(ThemeMode::Light),
                density: Density::Standard,
                motion: MotionPolicy::Inherit,
            }
        );

        let dark = PreviewPresentation {
            version: PRESENTATION_VERSION,
            mode: ThemeMode::Dark,
            light_variant: "paper-light".into(),
            dark_variant: "rose-pine-moon".into(),
            contrast: 62.5,
            density: Density::Compact,
            motion: MotionPolicy::Reduced,
        };
        let encoded_dark = encode_presentation(&dark);
        assert!(encoded_dark.contains(r#""density":"compact""#));
        assert!(encoded_dark.contains(r#""motion":"reduced""#));
        assert_eq!(parse_presentation(&encoded_dark), Some(dark.clone()));
        assert_eq!(
            dark.to_preferences(),
            ThemePreferences {
                version: PRESENTATION_VERSION,
                light_variant: "paper-light".into(),
                dark_variant: "rose-pine-moon".into(),
                contrast: 62.5,
                mode: Some(ThemeMode::Dark),
                density: Density::Compact,
                motion: MotionPolicy::Reduced,
            }
        );
    }

    #[test]
    fn presentation_parses_v1_messages_without_density_or_motion() {
        let legacy = r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60}"#;
        let parsed = parse_presentation(legacy).unwrap();
        assert_eq!(parsed.density, Density::Standard);
        assert_eq!(parsed.motion, MotionPolicy::Inherit);
    }

    #[test]
    fn presentation_rejects_invalid_messages() {
        for raw in [
            "",
            r#"{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-config:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-presentation:not-json"#,
            r#"ariadyne-embed-presentation:[]"#,
            r#"ariadyne-embed-presentation:{"v":99,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-presentation:{"v":0,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-presentation:{"v":1.0,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-presentation:{"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"sepia","light":"paper-light","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-presentation:{"v":1,"light":"paper-light","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"Paper-light","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper light","dark":"paper-dark","contrast":60}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"bad/id","contrast":60}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":-1}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":100.1}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":NaN}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":1e999}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":"60"}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":null}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60,"density":"dense"}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60,"density":2}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60,"density":null}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60,"motion":"wild"}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60,"motion":true}"#,
            r#"ariadyne-embed-presentation:{"v":1,"mode":"light","light":"paper-light","dark":"paper-dark","contrast":60,"motion":null}"#,
        ] {
            assert_eq!(
                parse_presentation(raw),
                None,
                "expected rejection for {raw}"
            );
        }
    }

    #[test]
    fn workflow_custom_theme_resolves_light_and_dark() {
        let spec = workflow_custom_theme();
        assert_eq!(spec.id, "atelier-custom");
        assert_eq!(spec.light.id, "atelier-custom-light");
        assert_eq!(spec.dark.id, "atelier-custom-dark");
        let light = ariadyne_ui::theme::resolve_theme(&spec, ThemeMode::Light, 60.0);
        assert!(light.is_ok(), "Atelier light failed: {light:?}");
        let dark = ariadyne_ui::theme::resolve_theme(&spec, ThemeMode::Dark, 60.0);
        assert!(dark.is_ok(), "Atelier dark failed: {dark:?}");
    }
}
