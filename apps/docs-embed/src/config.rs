//! Shared wire format for the static URL and subsequent messages.
use ariadyne_ui::ui::ControlRadius;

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
    (id != 0 && height != 0).then_some((id, height, mounted))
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
        assert_eq!(parse_reply(&resize(7, 504)), Some((7, 504, false)));
    }

    #[test]
    fn invalid_or_uncorrelated_messages_cannot_signal_readiness() {
        for data in [
            LISTENING,
            "ariadyne-embed-ready",
            "ariadyne-embed-height:502",
            "ariadyne-embed-mounted:1:0",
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
}
