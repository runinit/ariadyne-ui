//! Checked sRGB colour types, compositing, and WCAG 2.2 contrast calculations.

use crate::motion::geometry::js_round;
use std::{error::Error, fmt, str::FromStr};

/// Validation error returned when parsing a hex colour or constructing an [`Rgba`] value.
#[derive(Clone, Debug, PartialEq)]
pub enum ColorParseError {
    /// Input did not begin with `#`.
    MissingHash,
    /// Input length was neither 4 (`#RGB`) nor 7 (`#RRGGBB`).
    InvalidLength {
        /// Byte length of the rejected input.
        len: usize,
    },
    /// Input contained a non-hexadecimal character in a colour channel.
    InvalidHexDigit {
        /// Byte offset of the offending character.
        position: usize,
        /// Rejected character.
        ch: char,
    },
    /// Alpha value was non-finite or outside `0.0..=1.0`.
    InvalidAlpha(f64),
}

impl fmt::Display for ColorParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingHash => write!(f, "colour hex string must start with '#'"),
            Self::InvalidLength { len } => {
                write!(
                    f,
                    "colour hex string must be #RGB (4 bytes) or #RRGGBB (7 bytes), got {len}"
                )
            }
            Self::InvalidHexDigit { position, ch } => {
                write!(f, "invalid hex digit '{ch}' at byte offset {position}")
            }
            Self::InvalidAlpha(alpha) => {
                write!(f, "alpha must be finite and within 0.0..=1.0, got {alpha}")
            }
        }
    }
}

impl Error for ColorParseError {}

/// An opaque 8-bit-per-channel sRGB colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    /// Red channel (`0..=255`).
    pub r: u8,
    /// Green channel (`0..=255`).
    pub g: u8,
    /// Blue channel (`0..=255`).
    pub b: u8,
}

impl Rgb {
    /// Pure black (`#000000`).
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    /// Pure white (`#FFFFFF`).
    pub const WHITE: Self = Self {
        r: 255,
        g: 255,
        b: 255,
    };

    /// Constructs an [`Rgb`] colour from individual channel bytes.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parses a strict `#RGB` or `#RRGGBB` ASCII hex string.
    ///
    /// Never trims whitespace or silently substitutes `0` for malformed channels.
    pub fn parse_hex(input: &str) -> Result<Self, ColorParseError> {
        let bytes = input.as_bytes();
        if bytes.first() != Some(&b'#') {
            return Err(ColorParseError::MissingHash);
        }
        match bytes.len() {
            4 => {
                let r = parse_hex_nibble(bytes[1], 1)?;
                let g = parse_hex_nibble(bytes[2], 2)?;
                let b = parse_hex_nibble(bytes[3], 3)?;
                Ok(Self {
                    r: r * 17,
                    g: g * 17,
                    b: b * 17,
                })
            }
            7 => {
                let r = parse_hex_byte(bytes[1], bytes[2], 1)?;
                let g = parse_hex_byte(bytes[3], bytes[4], 3)?;
                let b = parse_hex_byte(bytes[5], bytes[6], 5)?;
                Ok(Self { r, g, b })
            }
            len => Err(ColorParseError::InvalidLength { len }),
        }
    }

    /// Formats this colour as lowercase `#rrggbb`.
    #[must_use]
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Linearly mixes `self` toward `other` in sRGB space using JS half-up rounding.
    ///
    /// Non-finite amounts default to `0.0`; finite amounts clamp to `0.0..=1.0`.
    #[must_use]
    pub fn mix(self, other: Self, amount: f64) -> Self {
        let t = if amount.is_finite() {
            amount.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let channel = |a: u8, b: u8| -> u8 {
            let af = f64::from(a);
            let bf = f64::from(b);
            js_round(af + (bf - af) * t).clamp(0.0, 255.0) as u8
        };
        Self {
            r: channel(self.r, other.r),
            g: channel(self.g, other.g),
            b: channel(self.b, other.b),
        }
    }

    /// Composites `self` over an opaque `background` using straight sRGB source-over alpha.
    #[must_use]
    pub fn composite_over(self, background: Self, alpha: f64) -> Self {
        background.mix(self, alpha)
    }

    /// Computes WCAG 2.2 relative luminance in `0.0..=1.0`.
    #[must_use]
    pub fn relative_luminance(self) -> f64 {
        let linear = |channel: u8| {
            let c = f64::from(channel) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        linear(self.r) * 0.2126 + linear(self.g) * 0.7152 + linear(self.b) * 0.0722
    }

    /// Computes WCAG 2.2 contrast ratio between two opaque colours (`1.0..=21.0`).
    #[must_use]
    pub fn contrast_ratio(self, other: Self) -> f64 {
        let x = self.relative_luminance();
        let y = other.relative_luminance();
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }
}

impl FromStr for Rgb {
    type Err = ColorParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_hex(s)
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// Computes the WCAG 2.2 contrast ratio of `foreground` painted at `alpha` over `background`.
#[must_use]
pub fn composited_contrast_ratio(foreground: Rgb, alpha: f64, background: Rgb) -> f64 {
    foreground
        .composite_over(background, alpha)
        .contrast_ratio(background)
}

/// An sRGB colour paired with a validated alpha channel in `0.0..=1.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    rgb: Rgb,
    alpha: f64,
}

impl Rgba {
    /// Creates a checked [`Rgba`] colour, rejecting non-finite or out-of-range alpha values.
    pub fn new(rgb: Rgb, alpha: f64) -> Result<Self, ColorParseError> {
        if !alpha.is_finite() || !(0.0..=1.0).contains(&alpha) {
            return Err(ColorParseError::InvalidAlpha(alpha));
        }
        Ok(Self { rgb, alpha })
    }

    /// Internal constructor for verified compile-time literal scrim definitions.
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub const fn new_const(rgb: Rgb, alpha: f64) -> Self {
        Self { rgb, alpha }
    }

    /// Returns the opaque RGB channels.
    #[must_use]
    pub const fn rgb(self) -> Rgb {
        self.rgb
    }

    /// Returns the alpha channel in `0.0..=1.0`.
    #[must_use]
    pub const fn alpha(self) -> f64 {
        self.alpha
    }

    /// Formats as compact CSS `rgba(r,g,b,a)` matching `tokens.css` conventions (e.g. `.46`).
    #[must_use]
    pub fn to_css(self) -> String {
        let alpha = if self.alpha == 0.0 {
            "0".to_string()
        } else if (self.alpha - 1.0).abs() < f64::EPSILON {
            "1".to_string()
        } else {
            let formatted = format!("{:.4}", self.alpha);
            let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
            trimmed
                .strip_prefix("0.")
                .map_or_else(|| trimmed.to_string(), |frac| format!(".{frac}"))
        };
        format!("rgba({},{},{},{alpha})", self.rgb.r, self.rgb.g, self.rgb.b)
    }
}

fn parse_hex_nibble(byte: u8, position: usize) -> Result<u8, ColorParseError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(ColorParseError::InvalidHexDigit {
            position,
            ch: char::from(byte),
        }),
    }
}

fn parse_hex_byte(hi: u8, lo: u8, position: usize) -> Result<u8, ColorParseError> {
    let high = parse_hex_nibble(hi, position)?;
    let low = parse_hex_nibble(lo, position + 1)?;
    Ok((high << 4) | low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_short_and_full_hex_and_rejects_malformed_inputs() {
        assert_eq!(Rgb::parse_hex("#fff"), Ok(Rgb::WHITE));
        assert_eq!(Rgb::parse_hex("#000"), Ok(Rgb::BLACK));
        assert_eq!(Rgb::parse_hex("#f0a"), Ok(Rgb::new(0xff, 0x00, 0xaa)));
        assert_eq!(Rgb::parse_hex("#F0A4CC"), Ok(Rgb::new(0xf0, 0xa4, 0xcc)));
        assert_eq!(Rgb::parse_hex("#26282d").unwrap().to_hex(), "#26282d");

        for bad in [
            "",
            "fff",
            "F0A4CC",
            "#12",
            "#1234",
            "#12345",
            "#12345678",
            "#GGGGGG",
            "#12g456",
            " #ffffff",
            "#ffffff ",
        ] {
            assert!(Rgb::parse_hex(bad).is_err(), "expected error for {bad:?}");
        }
    }

    #[test]
    fn rgba_validates_alpha_and_formats_compact_css() {
        assert_eq!(
            Rgba::new(Rgb::new(19, 24, 32), 0.46).unwrap().to_css(),
            "rgba(19,24,32,.46)"
        );
        assert_eq!(
            Rgba::new(Rgb::BLACK, 0.66).unwrap().to_css(),
            "rgba(0,0,0,.66)"
        );
        assert_eq!(
            Rgba::new(Rgb::WHITE, 0.0).unwrap().to_css(),
            "rgba(255,255,255,0)"
        );
        assert_eq!(
            Rgba::new(Rgb::WHITE, 1.0).unwrap().to_css(),
            "rgba(255,255,255,1)"
        );
        assert!(Rgba::new(Rgb::BLACK, -0.1).is_err());
        assert!(Rgba::new(Rgb::BLACK, 1.01).is_err());
        assert!(Rgba::new(Rgb::BLACK, f64::NAN).is_err());
        assert!(Rgba::new(Rgb::BLACK, f64::INFINITY).is_err());
    }

    #[test]
    fn contrast_and_compositing_match_wcag_expectations() {
        assert!((Rgb::WHITE.contrast_ratio(Rgb::BLACK) - 21.0).abs() < 1e-9);
        assert!((Rgb::WHITE.contrast_ratio(Rgb::WHITE) - 1.0).abs() < 1e-9);
        let solid = Rgb::new(0x14, 0x17, 0x1b).contrast_ratio(Rgb::new(0xf0, 0xa4, 0xcc));
        let hint_78 =
            composited_contrast_ratio(Rgb::new(0x14, 0x17, 0x1b), 0.78, Rgb::new(0xf0, 0xa4, 0xcc));
        assert!(solid > 9.0 && hint_78 > 4.5 && hint_78 < solid);
    }
}
