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
