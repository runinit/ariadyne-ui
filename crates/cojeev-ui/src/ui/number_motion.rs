//! Locale-aware number formatting, part decomposition, interpolation, stepping, and input parsing.
//!
//! Shared between [`super::AnimatedNumber`] and `NumberInput`. On `wasm32`, formatting delegates
//! directly to the browser's `Intl.NumberFormat` so every locale, currency, and numbering system
//! matches upstream with no embedded ICU tables. On native targets (SSR and unit tests), a
//! compact pure-Rust formatter covers common locales and options (`en-US`, `de-DE`, `ar-EG`,
//! `hi-IN`, currency with accounting sign, percent, scientific notation, grouping, and digit limits).

/// Formatting style, matching `Intl.NumberFormatOptions.style`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberFormatStyle {
    /// Plain decimal number.
    #[default]
    Decimal,
    /// Currency amount using [`NumberFormatOptions::currency`].
    Currency,
    /// Percentage (multiplies by 100 and adds the locale percent sign).
    Percent,
    /// Measurement using [`NumberFormatOptions::unit`].
    Unit,
}

impl NumberFormatStyle {
    fn as_str(self) -> &'static str {
        match self {
            Self::Decimal => "decimal",
            Self::Currency => "currency",
            Self::Percent => "percent",
            Self::Unit => "unit",
        }
    }
}

/// Negative sign display for currency values, matching `Intl.NumberFormatOptions.currencySign`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurrencySign {
    /// Locale minus sign.
    #[default]
    Standard,
    /// Accounting parentheses where the locale uses them.
    Accounting,
}

impl CurrencySign {
    fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Accounting => "accounting",
        }
    }
}

/// Formatting notation, matching `Intl.NumberFormatOptions.notation`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberNotation {
    /// Standard positional notation.
    #[default]
    Standard,
    /// Scientific notation (e.g. `1.235E5`).
    Scientific,
    /// Engineering notation (exponent multiple of 3).
    Engineering,
    /// Compact notation (e.g. `1.2K`).
    Compact,
}

impl NumberNotation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Scientific => "scientific",
            Self::Engineering => "engineering",
            Self::Compact => "compact",
        }
    }
}

/// Compact notation length, matching `Intl.NumberFormatOptions.compactDisplay`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompactDisplay {
    /// Abbreviated suffix (e.g. `1.2K`).
    #[default]
    Short,
    /// Full word suffix (e.g. `1.2 thousand`).
    Long,
}

impl CompactDisplay {
    fn as_str(self) -> &'static str {
        match self {
            Self::Short => "short",
            Self::Long => "long",
        }
    }
}

/// Sign display policy, matching `Intl.NumberFormatOptions.signDisplay`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SignDisplay {
    /// Show sign for negative numbers only.
    #[default]
    Auto,
    /// Never show a sign.
    Never,
    /// Always show a sign, including for zero.
    Always,
    /// Show a sign for positive and negative numbers, not zero.
    ExceptZero,
    /// Show a sign for negative non-zero numbers only.
    Negative,
}

impl SignDisplay {
    fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Never => "never",
            Self::Always => "always",
            Self::ExceptZero => "exceptZero",
            Self::Negative => "negative",
        }
    }
}

/// Unit display width, matching `Intl.NumberFormatOptions.unitDisplay`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnitDisplay {
    /// Abbreviated unit label.
    #[default]
    Short,
    /// Full unit name.
    Long,
    /// Minimal unit symbol.
    Narrow,
}

impl UnitDisplay {
    fn as_str(self) -> &'static str {
        match self {
            Self::Short => "short",
            Self::Long => "long",
            Self::Narrow => "narrow",
        }
    }
}

/// Options controlling locale-aware number formatting, matching `Intl.NumberFormatOptions`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NumberFormatOptions {
    /// Formatting style (`decimal`, `currency`, `percent`, or `unit`).
    pub style: Option<NumberFormatStyle>,
    /// ISO 4217 currency code (for example `"USD"` or `"EUR"`).
    pub currency: Option<String>,
    /// Standard or accounting presentation for negative currencies.
    pub currency_sign: Option<CurrencySign>,
    /// Standard, scientific, engineering, or compact notation.
    pub notation: Option<NumberNotation>,
    /// Short or long suffix when `notation` is [`NumberNotation::Compact`].
    pub compact_display: Option<CompactDisplay>,
    /// Whether to insert locale grouping separators.
    pub use_grouping: Option<bool>,
    /// Minimum integer digits (zero-padded).
    pub minimum_integer_digits: Option<u8>,
    /// Minimum fraction digits (zero-padded).
    pub minimum_fraction_digits: Option<u8>,
    /// Maximum fraction digits (rounded).
    pub maximum_fraction_digits: Option<u8>,
    /// Minimum significant digits.
    pub minimum_significant_digits: Option<u8>,
    /// Maximum significant digits.
    pub maximum_significant_digits: Option<u8>,
    /// When to render positive/negative signs.
    pub sign_display: Option<SignDisplay>,
    /// Unicode numbering system (for example `"latn"` or `"arab"`).
    pub numbering_system: Option<String>,
    /// UTS 35 unit identifier (for example `"kilometer-per-hour"`).
    pub unit: Option<String>,
    /// Display length for [`NumberFormatOptions::unit`].
    pub unit_display: Option<UnitDisplay>,
}

impl NumberFormatOptions {
    /// Canonical cache signature for all configured options.
    pub(crate) fn signature_key(&self) -> String {
        let mut entries = Vec::new();
        let mut push_str = |k: &str, v: &str| entries.push(format!("\"{k}\":\"{v}\""));
        if let Some(v) = self.style {
            push_str("style", v.as_str());
        }
        if let Some(v) = &self.currency {
            push_str("currency", v);
        }
        if let Some(v) = self.currency_sign {
            push_str("currencySign", v.as_str());
        }
        if let Some(v) = self.notation {
            push_str("notation", v.as_str());
        }
        if let Some(v) = self.compact_display {
            push_str("compactDisplay", v.as_str());
        }
        if let Some(v) = self.use_grouping {
            push_str("useGrouping", if v { "true" } else { "false" });
        }
        if let Some(v) = self.minimum_integer_digits {
            push_str("minimumIntegerDigits", &v.to_string());
        }
        if let Some(v) = self.minimum_fraction_digits {
            push_str("minimumFractionDigits", &v.to_string());
        }
        if let Some(v) = self.maximum_fraction_digits {
            push_str("maximumFractionDigits", &v.to_string());
        }
        if let Some(v) = self.minimum_significant_digits {
            push_str("minimumSignificantDigits", &v.to_string());
        }
        if let Some(v) = self.maximum_significant_digits {
            push_str("maximumSignificantDigits", &v.to_string());
        }
        if let Some(v) = self.sign_display {
            push_str("signDisplay", v.as_str());
        }
        if let Some(v) = &self.numbering_system {
            push_str("numberingSystem", v);
        }
        if let Some(v) = &self.unit {
            push_str("unit", v);
        }
        if let Some(v) = self.unit_display {
            push_str("unitDisplay", v.as_str());
        }
        format!("{{{}}}", entries.join(","))
    }
}

/// One typed piece from `formatToParts`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FormattedPart {
    pub kind: String,
    pub value: String,
}

/// One visual unit for rolling digit wheels.
#[cfg_attr(
    not(any(test, target_arch = "wasm32")),
    allow(dead_code, reason = "used on wasm32 and in unit tests")
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumberPart {
    pub key: String,
    pub text: String,
    pub digit: Option<usize>,
    pub glyphs: Option<[String; 10]>,
}

/// Locale-aware number formatter backed by `Intl.NumberFormat` on `wasm32` and a compact
/// pure-Rust implementation on native targets.
#[derive(Clone)]
pub(crate) struct NumberFormatter {
    #[cfg(target_arch = "wasm32")]
    inner: wasm_impl::WasmFormatter,
    #[cfg(not(target_arch = "wasm32"))]
    inner: native_impl::NativeFormatter,
}

impl NumberFormatter {
    pub fn new(locale: &str, options: &NumberFormatOptions) -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            Self {
                inner: wasm_impl::WasmFormatter::new(locale, options),
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self {
                inner: native_impl::NativeFormatter::new(locale, options),
            }
        }
    }

    pub fn format(&self, value: f64) -> String {
        self.inner.format(value)
    }

    pub fn format_to_parts(&self, value: f64) -> Vec<FormattedPart> {
        self.inner.format_to_parts(value)
    }

    #[cfg_attr(
        not(any(test, target_arch = "wasm32")),
        allow(dead_code, reason = "used on wasm32 and in unit tests")
    )]
    pub fn resolved_options(&self) -> (String, String) {
        self.inner.resolved_options()
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_impl {
    use super::{FormattedPart, NumberFormatOptions};
    use js_sys::{Array, Function, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue};

    #[derive(Clone)]
    pub(super) struct WasmFormatter {
        instance: Object,
    }

    fn construct(locale: &str, options: &Object) -> Option<Object> {
        let intl = Reflect::get(&js_sys::global(), &JsValue::from_str("Intl")).ok()?;
        let ctor = Reflect::get(&intl, &JsValue::from_str("NumberFormat")).ok()?;
        let ctor = ctor.dyn_into::<Function>().ok()?;
        let args = Array::of2(&JsValue::from_str(locale), options);
        Reflect::construct(&ctor, &args)
            .ok()?
            .dyn_into::<Object>()
            .ok()
    }

    fn build_options(options: &NumberFormatOptions) -> Object {
        let obj = Object::new();
        let set_str = |k: &str, v: &str| {
            let _ = Reflect::set(&obj, &JsValue::from_str(k), &JsValue::from_str(v));
        };
        let set_num = |k: &str, v: u8| {
            let _ = Reflect::set(
                &obj,
                &JsValue::from_str(k),
                &JsValue::from_f64(f64::from(v)),
            );
        };
        if let Some(v) = options.style {
            set_str("style", v.as_str());
        }
        if let Some(v) = &options.currency {
            set_str("currency", v);
        }
        if let Some(v) = options.currency_sign {
            set_str("currencySign", v.as_str());
        }
        if let Some(v) = options.notation {
            set_str("notation", v.as_str());
        }
        if let Some(v) = options.compact_display {
            set_str("compactDisplay", v.as_str());
        }
        if let Some(v) = options.use_grouping {
            let _ = Reflect::set(
                &obj,
                &JsValue::from_str("useGrouping"),
                &JsValue::from_bool(v),
            );
        }
        if let Some(v) = options.minimum_integer_digits {
            set_num("minimumIntegerDigits", v);
        }
        if let Some(v) = options.minimum_fraction_digits {
            set_num("minimumFractionDigits", v);
        }
        if let Some(v) = options.maximum_fraction_digits {
            set_num("maximumFractionDigits", v);
        }
        if let Some(v) = options.minimum_significant_digits {
            set_num("minimumSignificantDigits", v);
        }
        if let Some(v) = options.maximum_significant_digits {
            set_num("maximumSignificantDigits", v);
        }
        if let Some(v) = options.sign_display {
            set_str("signDisplay", v.as_str());
        }
        if let Some(v) = &options.numbering_system {
            set_str("numberingSystem", v);
        }
        if let Some(v) = &options.unit {
            set_str("unit", v);
        }
        if let Some(v) = options.unit_display {
            set_str("unitDisplay", v.as_str());
        }
        obj
    }

    impl WasmFormatter {
        pub(super) fn new(locale: &str, options: &NumberFormatOptions) -> Self {
            let opts = build_options(options);
            let instance = construct(locale, &opts)
                .or_else(|| construct("en-US", &opts))
                .or_else(|| construct("en-US", &Object::new()))
                .unwrap_or_default();
            Self { instance }
        }

        pub(super) fn format(&self, value: f64) -> String {
            let Ok(method) = Reflect::get(&self.instance, &JsValue::from_str("format")) else {
                return value.to_string();
            };
            let Ok(func) = method.dyn_into::<Function>() else {
                return value.to_string();
            };
            func.call1(&self.instance, &JsValue::from_f64(value))
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_else(|| value.to_string())
        }

        pub(super) fn format_to_parts(&self, value: f64) -> Vec<FormattedPart> {
            let Ok(method) = Reflect::get(&self.instance, &JsValue::from_str("formatToParts"))
            else {
                return vec![FormattedPart {
                    kind: "integer".into(),
                    value: self.format(value),
                }];
            };
            let Ok(func) = method.dyn_into::<Function>() else {
                return vec![FormattedPart {
                    kind: "integer".into(),
                    value: self.format(value),
                }];
            };
            let Ok(result) = func.call1(&self.instance, &JsValue::from_f64(value)) else {
                return vec![FormattedPart {
                    kind: "integer".into(),
                    value: self.format(value),
                }];
            };
            let array = Array::from(&result);
            let mut out = Vec::with_capacity(array.length() as usize);
            for item in array.iter() {
                let kind = Reflect::get(&item, &JsValue::from_str("type"))
                    .ok()
                    .and_then(|v| v.as_string())
                    .unwrap_or_default();
                let val = Reflect::get(&item, &JsValue::from_str("value"))
                    .ok()
                    .and_then(|v| v.as_string())
                    .unwrap_or_default();
                out.push(FormattedPart { kind, value: val });
            }
            out
        }

        #[cfg_attr(not(test), allow(dead_code, reason = "used by unit tests"))]
        pub(super) fn resolved_options(&self) -> (String, String) {
            let fallback = ("en-US".to_string(), "latn".to_string());
            let Ok(method) = Reflect::get(&self.instance, &JsValue::from_str("resolvedOptions"))
            else {
                return fallback;
            };
            let Ok(func) = method.dyn_into::<Function>() else {
                return fallback;
            };
            let Ok(resolved) = func.call0(&self.instance) else {
                return fallback;
            };
            let locale = Reflect::get(&resolved, &JsValue::from_str("locale"))
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_else(|| "en-US".to_string());
            let numbering_system = Reflect::get(&resolved, &JsValue::from_str("numberingSystem"))
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_else(|| "latn".to_string());
            (locale, numbering_system)
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native_impl {
    use super::{
        CurrencySign, FormattedPart, NumberFormatOptions, NumberFormatStyle, NumberNotation,
        SignDisplay,
    };

    const ARABIC_DIGITS: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];

    #[derive(Clone, Copy)]
    struct LocaleData {
        #[cfg_attr(not(test), allow(dead_code, reason = "used by unit tests"))]
        canonical: &'static str,
        numbering_system: &'static str,
        decimal: &'static str,
        group: &'static str,
        indian_grouping: bool,
        bidi_minus_prefix: &'static str,
        currency_after: bool,
        currency_rtl_mark: bool,
        usd_symbol: &'static str,
    }

    fn locale_data(locale: &str) -> LocaleData {
        let lower = locale.to_ascii_lowercase();
        if lower.starts_with("de") {
            LocaleData {
                canonical: "de-DE",
                numbering_system: "latn",
                decimal: ",",
                group: ".",
                indian_grouping: false,
                bidi_minus_prefix: "",
                currency_after: true,
                currency_rtl_mark: false,
                usd_symbol: "$",
            }
        } else if lower.starts_with("ar") {
            LocaleData {
                canonical: "ar-EG",
                numbering_system: "arab",
                decimal: "٫",
                group: "٬",
                indian_grouping: false,
                bidi_minus_prefix: "\u{061c}",
                currency_after: true,
                currency_rtl_mark: true,
                usd_symbol: "US$",
            }
        } else if lower.starts_with("hi") {
            LocaleData {
                canonical: "hi-IN",
                numbering_system: "latn",
                decimal: ".",
                group: ",",
                indian_grouping: true,
                bidi_minus_prefix: "",
                currency_after: false,
                currency_rtl_mark: false,
                usd_symbol: "$",
            }
        } else {
            LocaleData {
                canonical: "en-US",
                numbering_system: "latn",
                decimal: ".",
                group: ",",
                indian_grouping: false,
                bidi_minus_prefix: "",
                currency_after: false,
                currency_rtl_mark: false,
                usd_symbol: "$",
            }
        }
    }

    #[derive(Clone)]
    pub(super) struct NativeFormatter {
        locale: LocaleData,
        numbering_system: String,
        options: NumberFormatOptions,
    }

    impl NativeFormatter {
        pub(super) fn new(locale: &str, options: &NumberFormatOptions) -> Self {
            let data = locale_data(locale);
            let numbering_system = options
                .numbering_system
                .clone()
                .unwrap_or_else(|| data.numbering_system.to_string());
            Self {
                locale: data,
                numbering_system,
                options: options.clone(),
            }
        }

        #[cfg_attr(not(test), allow(dead_code, reason = "used by unit tests"))]
        pub(super) fn resolved_options(&self) -> (String, String) {
            (
                self.locale.canonical.to_string(),
                self.numbering_system.clone(),
            )
        }

        fn map_digits(&self, s: &str) -> String {
            if self.numbering_system == "arab" {
                s.chars()
                    .map(|c| match c.to_digit(10) {
                        Some(d) => ARABIC_DIGITS[d as usize],
                        None => c,
                    })
                    .collect()
            } else {
                s.to_string()
            }
        }

        fn currency_symbol(&self) -> &str {
            match self.options.currency.as_deref() {
                Some("USD") => self.locale.usd_symbol,
                Some("EUR") => "€",
                Some("GBP") => "£",
                Some("JPY") => "¥",
                Some(other) => other,
                None => "",
            }
        }

        pub(super) fn format(&self, value: f64) -> String {
            self.format_to_parts(value)
                .into_iter()
                .map(|p| p.value)
                .collect()
        }

        pub(super) fn format_to_parts(&self, value: f64) -> Vec<FormattedPart> {
            let style = self.options.style.unwrap_or_default();
            let notation = self.options.notation.unwrap_or_default();
            let negative = value.is_sign_negative() && !value.is_nan();
            let scaled = if style == NumberFormatStyle::Percent {
                value.abs() * 100.0
            } else {
                value.abs()
            };

            let (default_min_frac, default_max_frac) = match style {
                NumberFormatStyle::Currency => (2, 2),
                NumberFormatStyle::Percent => (0, 0),
                _ => (0, 3),
            };
            let min_frac = self
                .options
                .minimum_fraction_digits
                .unwrap_or(default_min_frac) as usize;
            let max_frac =
                self.options
                    .maximum_fraction_digits
                    .unwrap_or(default_max_frac.max(min_frac as u8)) as usize;
            let min_int = self.options.minimum_integer_digits.unwrap_or(1) as usize;
            let use_grouping = self.options.use_grouping.unwrap_or(true)
                && !matches!(
                    notation,
                    NumberNotation::Scientific | NumberNotation::Engineering
                );

            let mut parts = Vec::new();
            let is_accounting = style == NumberFormatStyle::Currency
                && self.options.currency_sign == Some(CurrencySign::Accounting)
                && negative;
            let show_minus = match self.options.sign_display.unwrap_or_default() {
                SignDisplay::Auto => negative && !is_accounting,
                SignDisplay::Never => false,
                SignDisplay::Always => negative && !is_accounting,
                SignDisplay::ExceptZero => negative && scaled != 0.0 && !is_accounting,
                SignDisplay::Negative => negative && scaled != 0.0 && !is_accounting,
            };
            let show_plus = matches!(
                self.options.sign_display.unwrap_or_default(),
                SignDisplay::Always | SignDisplay::ExceptZero
            ) && !negative
                && (self.options.sign_display == Some(SignDisplay::Always) || scaled != 0.0);

            if is_accounting {
                parts.push(FormattedPart {
                    kind: "literal".into(),
                    value: "(".into(),
                });
            } else if show_minus {
                if !self.locale.bidi_minus_prefix.is_empty() {
                    parts.push(FormattedPart {
                        kind: "literal".into(),
                        value: self.locale.bidi_minus_prefix.into(),
                    });
                }
                parts.push(FormattedPart {
                    kind: "minusSign".into(),
                    value: "-".into(),
                });
            } else if show_plus {
                parts.push(FormattedPart {
                    kind: "plusSign".into(),
                    value: "+".into(),
                });
            }

            if style == NumberFormatStyle::Currency && self.locale.currency_rtl_mark {
                parts.push(FormattedPart {
                    kind: "literal".into(),
                    value: "\u{200f}".into(),
                });
            }
            if style == NumberFormatStyle::Currency && !self.locale.currency_after {
                parts.push(FormattedPart {
                    kind: "currency".into(),
                    value: self.currency_symbol().into(),
                });
            }

            if matches!(
                notation,
                NumberNotation::Scientific | NumberNotation::Engineering
            ) {
                let (mantissa, exp) = if scaled == 0.0 || !scaled.is_finite() {
                    (0.0, 0i32)
                } else {
                    let mut exp = scaled.log10().floor() as i32;
                    if notation == NumberNotation::Engineering {
                        exp = exp.div_euclid(3) * 3;
                    }
                    let m = scaled / 10_f64.powi(exp);
                    (m, exp)
                };
                let (int_str, frac_str) = format_fixed_half_up(mantissa, min_frac, max_frac);
                parts.push(FormattedPart {
                    kind: "integer".into(),
                    value: self.map_digits(&int_str),
                });
                if !frac_str.is_empty() {
                    parts.push(FormattedPart {
                        kind: "decimal".into(),
                        value: self.locale.decimal.into(),
                    });
                    parts.push(FormattedPart {
                        kind: "fraction".into(),
                        value: self.map_digits(&frac_str),
                    });
                }
                parts.push(FormattedPart {
                    kind: "exponentSeparator".into(),
                    value: "E".into(),
                });
                if exp < 0 {
                    parts.push(FormattedPart {
                        kind: "exponentMinusSign".into(),
                        value: "-".into(),
                    });
                }
                parts.push(FormattedPart {
                    kind: "exponentInteger".into(),
                    value: self.map_digits(&exp.unsigned_abs().to_string()),
                });
            } else {
                let (mut int_str, frac_str) = format_fixed_half_up(scaled, min_frac, max_frac);
                if int_str.len() < min_int {
                    int_str = format!("{:0>width$}", int_str, width = min_int);
                }
                push_grouped_integer(&mut parts, &int_str, self.locale, use_grouping, |s| {
                    self.map_digits(s)
                });
                if !frac_str.is_empty() {
                    parts.push(FormattedPart {
                        kind: "decimal".into(),
                        value: self.locale.decimal.into(),
                    });
                    parts.push(FormattedPart {
                        kind: "fraction".into(),
                        value: self.map_digits(&frac_str),
                    });
                }
            }

            if style == NumberFormatStyle::Percent {
                parts.push(FormattedPart {
                    kind: "percentSign".into(),
                    value: "%".into(),
                });
            }
            if style == NumberFormatStyle::Currency && self.locale.currency_after {
                parts.push(FormattedPart {
                    kind: "literal".into(),
                    value: "\u{00a0}".into(),
                });
                parts.push(FormattedPart {
                    kind: "currency".into(),
                    value: self.currency_symbol().into(),
                });
            }
            if is_accounting {
                parts.push(FormattedPart {
                    kind: "literal".into(),
                    value: ")".into(),
                });
            }
            parts
        }
    }

    /// Formats a non-negative finite number with round-half-away-from-zero semantics.
    fn format_fixed_half_up(value: f64, min_frac: usize, max_frac: usize) -> (String, String) {
        if !value.is_finite() {
            return (value.to_string(), String::new());
        }
        let max_frac = max_frac.max(min_frac);
        // Produce high-precision decimal digits, then round half away from zero at `max_frac`.
        let raw = format!("{value:.prec$}", prec = max_frac.saturating_add(6));
        let (int_part, frac_part) = raw.split_once('.').unwrap_or((&raw, ""));
        let mut digits: Vec<u8> = int_part
            .bytes()
            .chain(frac_part.bytes().take(max_frac))
            .filter_map(|b| b.is_ascii_digit().then_some(b - b'0'))
            .collect();
        let round_up = frac_part
            .as_bytes()
            .get(max_frac)
            .is_some_and(|&b| b >= b'5');
        if round_up {
            let mut carry = true;
            for d in digits.iter_mut().rev() {
                if *d < 9 {
                    *d += 1;
                    carry = false;
                    break;
                }
                *d = 0;
            }
            if carry {
                digits.insert(0, 1);
            }
        }
        let split = digits.len().saturating_sub(max_frac);
        let int_str: String = digits[..split].iter().map(|d| (b'0' + d) as char).collect();
        let mut frac_str: String = digits[split..].iter().map(|d| (b'0' + d) as char).collect();
        while frac_str.len() > min_frac && frac_str.ends_with('0') {
            frac_str.pop();
        }
        let int_str = if int_str.is_empty() {
            "0".to_string()
        } else {
            int_str
        };
        (int_str, frac_str)
    }

    fn push_grouped_integer(
        parts: &mut Vec<FormattedPart>,
        int_str: &str,
        locale: LocaleData,
        use_grouping: bool,
        map_digits: impl Fn(&str) -> String,
    ) {
        if !use_grouping || int_str.len() <= 3 {
            parts.push(FormattedPart {
                kind: "integer".into(),
                value: map_digits(int_str),
            });
            return;
        }
        let mut groups = Vec::new();
        let mut end = int_str.len();
        let first_size = 3.min(end);
        groups.push(&int_str[end - first_size..end]);
        end -= first_size;
        let rest_size = if locale.indian_grouping { 2 } else { 3 };
        while end > 0 {
            let size = rest_size.min(end);
            groups.push(&int_str[end - size..end]);
            end -= size;
        }
        groups.reverse();
        for (i, group) in groups.into_iter().enumerate() {
            if i > 0 {
                parts.push(FormattedPart {
                    kind: "group".into(),
                    value: locale.group.into(),
                });
            }
            parts.push(FormattedPart {
                kind: "integer".into(),
                value: map_digits(group),
            });
        }
    }
}

/// Keeps Intl punctuation and bidi literals intact; only decimal digits become rolling wheels.
#[cfg_attr(
    not(any(test, target_arch = "wasm32")),
    allow(dead_code, reason = "used on wasm32 and in unit tests")
)]
pub(crate) fn number_parts(formatter: &NumberFormatter, value: f64) -> Vec<NumberPart> {
    let (locale, numbering_system) = formatter.resolved_options();
    let digit_formatter = NumberFormatter::new(
        &locale,
        &NumberFormatOptions {
            use_grouping: Some(false),
            numbering_system: Some(numbering_system),
            ..Default::default()
        },
    );
    let glyphs: [String; 10] = std::array::from_fn(|d| digit_formatter.format(d as f64));
    let parts = formatter.format_to_parts(value);
    let mut integer: isize = parts
        .iter()
        .filter(|part| part.kind == "integer")
        .map(|part| part.value.chars().count() as isize)
        .sum();
    let mut fraction: usize = 0;
    let mut occurrences: Vec<(String, usize)> = Vec::new();
    let mut out = Vec::new();
    for part in parts {
        if part.kind == "integer" || part.kind == "fraction" {
            for ch in part.value.chars() {
                let text = ch.to_string();
                let digit = glyphs.iter().position(|g| g == &text);
                let key = if part.kind == "integer" {
                    integer -= 1;
                    format!("integer:{integer}")
                } else {
                    let current = fraction;
                    fraction += 1;
                    format!("fraction:{current}")
                };
                out.push(NumberPart {
                    key,
                    text,
                    digit,
                    glyphs: digit.map(|_| glyphs.clone()),
                });
            }
        } else {
            let occurrence =
                if let Some((_, count)) = occurrences.iter_mut().find(|(k, _)| k == &part.kind) {
                    let current = *count;
                    *count += 1;
                    current
                } else {
                    occurrences.push((part.kind.clone(), 1));
                    0
                };
            out.push(NumberPart {
                key: format!("{}:{occurrence}", part.kind),
                text: part.value,
                digit: None,
                glyphs: None,
            });
        }
    }
    out
}

/// Chooses the next matching digit without resetting an interrupted fractional position.
#[cfg_attr(
    not(any(test, target_arch = "wasm32")),
    allow(dead_code, reason = "used on wasm32 and in unit tests")
)]
pub(crate) fn rolling_target(current: f64, digit: f64, direction: f64) -> f64 {
    let cycle = (current / 10.0).floor() * 10.0;
    let mut target = cycle + digit;
    if direction >= 0.0 && target < current - 1e-7 {
        target += 10.0;
    }
    if direction < 0.0 && target > current + 1e-7 {
        target -= 10.0;
    }
    target
}

/// Finite interpolation bounded even across opposite extreme values.
#[cfg_attr(
    not(any(test, target_arch = "wasm32")),
    allow(dead_code, reason = "used on wasm32 and in unit tests")
)]
pub(crate) fn mix_number(from: f64, to: f64, progress: f64) -> f64 {
    if progress >= 1.0 {
        return to;
    }
    if progress <= 0.0 {
        return from;
    }
    let js_sign = |n: f64| {
        if n > 0.0 {
            1
        } else if n < 0.0 {
            -1
        } else {
            0
        }
    };
    if js_sign(from) == js_sign(to) {
        from + (to - from) * progress
    } else {
        from * (1.0 - progress) + to * progress
    }
}

/// Matches JS `String(value)` formatting for finite numbers, including `-0` and scientific cutoff.
fn js_number_string(value: f64) -> String {
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0".to_string()
        } else {
            "0".to_string()
        };
    }
    let abs = value.abs();
    let sign = if value.is_sign_negative() { "-" } else { "" };
    if (1e-6..1e21).contains(&abs) {
        return format!("{value}");
    }
    // Use Rust's Ryū decimal output to build the shortest JS-style mantissa/exponent string.
    let plain = format!("{abs}");
    let (digits, decimal_pos): (String, i32) =
        if let Some((int_part, frac_part)) = plain.split_once('.') {
            if int_part == "0" {
                let leading_zeros = frac_part.bytes().take_while(|&b| b == b'0').count();
                let sig = frac_part[leading_zeros..].trim_end_matches('0');
                (sig.to_string(), -(leading_zeros as i32) - 1)
            } else {
                let combined = format!("{int_part}{frac_part}");
                (
                    combined.trim_end_matches('0').to_string(),
                    int_part.len() as i32 - 1,
                )
            }
        } else {
            (
                plain.trim_end_matches('0').to_string(),
                plain.len() as i32 - 1,
            )
        };
    let mut chars = digits.chars();
    let first = chars.next().unwrap_or('0');
    let rest: String = chars.collect();
    let exp_sign = if decimal_pos >= 0 { "+" } else { "" };
    if rest.is_empty() {
        format!("{sign}{first}e{exp_sign}{decimal_pos}")
    } else {
        format!("{sign}{first}.{rest}e{exp_sign}{decimal_pos}")
    }
}

fn decimal_places(number: f64) -> usize {
    let text = js_number_string(number);
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let exp: i32 = exponent.parse().unwrap_or(0);
    let frac_len = mantissa.split_once('.').map_or(0, |(_, f)| f.len()) as i32;
    (frac_len - exp).max(0) as usize
}

/// Base-aware decimal stepping with bounded precision that avoids floating-point tails.
#[cfg_attr(not(test), allow(dead_code, reason = "shared with Wave 2 NumberInput"))]
pub(crate) fn step_number(
    value: Option<f64>,
    direction: i8,
    step: f64,
    min: Option<f64>,
    max: Option<f64>,
) -> f64 {
    let amount = if step.is_finite() && step > 0.0 {
        step
    } else {
        1.0
    };
    let lower = min.filter(|v| v.is_finite()).unwrap_or(f64::NEG_INFINITY);
    let upper = max
        .filter(|v| v.is_finite())
        .map_or(f64::INFINITY, |m| m.max(lower));
    let base = if lower.is_finite() { lower } else { 0.0 };
    let Some(val) = value.filter(|v| v.is_finite()) else {
        let fallback = if lower.is_finite() {
            lower
        } else if upper.is_finite() && upper < 0.0 {
            upper
        } else {
            0.0
        };
        return fallback.max(lower).min(upper);
    };
    let dir = if direction >= 0 { 1.0 } else { -1.0 };
    let position = (val - base) / amount;
    let nearest = position.round();
    let aligned = (position - nearest).abs() < 1e-9;
    let next = if aligned {
        nearest + dir
    } else if direction > 0 {
        position.ceil()
    } else {
        position.floor()
    };
    let result = base + next * amount;
    let precision = decimal_places(base).max(decimal_places(amount));
    let clean = if result.is_finite() {
        let formatted = if precision <= 100 {
            format!("{result:.prec$}", prec = precision)
        } else {
            format!("{result:.14e}")
        };
        formatted.parse::<f64>().unwrap_or(val)
    } else {
        val
    };
    clean.max(lower).min(upper)
}

/// Parses editable decimal text in the chosen numbering system.
///
/// Returns `Some(None)` for empty/whitespace input, `None` for invalid or partial input, and
/// `Some(Some(value))` for a finite number.
#[cfg_attr(not(test), allow(dead_code, reason = "shared with Wave 2 NumberInput"))]
pub(crate) fn parse_number_input(text: &str, locale: &str) -> Option<Option<f64>> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Some(None);
    }
    let formatter = NumberFormatter::new(locale, &NumberFormatOptions::default());
    let parts = formatter.format_to_parts(-12345.6);
    let decimal = parts
        .iter()
        .find(|p| p.kind == "decimal")
        .map_or(".", |p| p.value.as_str());
    let group = parts
        .iter()
        .find(|p| p.kind == "group")
        .map(|p| p.value.as_str());
    let minus = parts
        .iter()
        .find(|p| p.kind == "minusSign")
        .map_or("-", |p| p.value.as_str());
    let mut normalized: String = trimmed
        .chars()
        .filter(|c| !matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}'))
        .collect();
    if let Some(group) = group {
        normalized = normalized.replace(group, "");
    }
    normalized = normalized.replace(decimal, ".").replace(minus, "-");
    let digits = NumberFormatter::new(
        locale,
        &NumberFormatOptions {
            use_grouping: Some(false),
            ..Default::default()
        },
    );
    for digit in 0..10 {
        normalized = normalized.replace(&digits.format(digit as f64), &digit.to_string());
    }
    if !is_valid_number_syntax(&normalized) {
        return None;
    }
    let value = normalized.parse::<f64>().ok()?;
    value.is_finite().then_some(Some(value))
}

fn is_valid_number_syntax(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    if matches!(bytes.get(i), Some(b'+' | b'-')) {
        i += 1;
    }
    let int_start = i;
    while matches!(bytes.get(i), Some(b'0'..=b'9')) {
        i += 1;
    }
    let has_int = i > int_start;
    let mut has_frac = false;
    if bytes.get(i) == Some(&b'.') {
        i += 1;
        let frac_start = i;
        while matches!(bytes.get(i), Some(b'0'..=b'9')) {
            i += 1;
        }
        has_frac = i > frac_start;
    }
    if !has_int && !has_frac {
        return false;
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(bytes.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let exp_start = i;
        while matches!(bytes.get(i), Some(b'0'..=b'9')) {
            i += 1;
        }
        if i == exp_start {
            return false;
        }
    }
    i == bytes.len()
}

/// Editable text preserving the number's full significant precision, including scientific notation.
#[cfg_attr(not(test), allow(dead_code, reason = "shared with Wave 2 NumberInput"))]
pub(crate) fn number_input_text(value: f64, locale: &str) -> String {
    let formatter = NumberFormatter::new(
        locale,
        &NumberFormatOptions {
            use_grouping: Some(false),
            ..Default::default()
        },
    );
    let parts = formatter.format_to_parts(-1.5);
    let decimal = parts
        .iter()
        .find(|p| p.kind == "decimal")
        .map_or(".", |p| p.value.as_str());
    let minus = parts
        .iter()
        .find(|p| p.kind == "minusSign")
        .map_or("-", |p| p.value.as_str());
    let glyphs: [String; 10] = std::array::from_fn(|d| formatter.format(d as f64));
    let mut out = String::new();
    for ch in js_number_string(value).chars() {
        match ch {
            '.' => out.push_str(decimal),
            '-' => out.push_str(minus),
            '0'..='9' => out.push_str(&glyphs[(ch as u8 - b'0') as usize]),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Ported from `upstream/tests/number-motion.test.ts`.
    #[test]
    fn formatted_parts_retain_localized_signs_grouping_fractions_and_exponent_text() {
        let cases = [
            (
                "en-US",
                NumberFormatOptions {
                    style: Some(NumberFormatStyle::Currency),
                    currency: Some("USD".into()),
                    currency_sign: Some(CurrencySign::Accounting),
                    ..Default::default()
                },
            ),
            (
                "de-DE",
                NumberFormatOptions {
                    minimum_fraction_digits: Some(2),
                    ..Default::default()
                },
            ),
            (
                "ar-EG",
                NumberFormatOptions {
                    minimum_fraction_digits: Some(2),
                    ..Default::default()
                },
            ),
            (
                "hi-IN",
                NumberFormatOptions {
                    use_grouping: Some(true),
                    ..Default::default()
                },
            ),
            (
                "en-US",
                NumberFormatOptions {
                    notation: Some(NumberNotation::Scientific),
                    ..Default::default()
                },
            ),
        ];
        for (locale, options) in cases {
            let formatter = NumberFormatter::new(locale, &options);
            for value in [-123456.75, 0.0, 123456789.125] {
                let parts = number_parts(&formatter, value);
                let joined: String = parts.iter().map(|p| p.text.as_str()).collect();
                assert_eq!(joined, formatter.format(value), "{locale} {value}");
                let keys: HashSet<_> = parts.iter().map(|p| p.key.as_str()).collect();
                assert_eq!(keys.len(), parts.len(), "{locale} {value}");
                for part in parts.iter().filter(|p| p.digit.is_some()) {
                    let digit = part.digit.unwrap();
                    let glyphs = part.glyphs.as_ref().unwrap();
                    assert_eq!(glyphs[digit], part.text, "{locale} {value}");
                }
            }
        }
    }

    /// Ported from `upstream/tests/number-motion.test.ts`.
    #[test]
    fn rolling_retargets_preserve_fractional_position_and_travel_in_direction() {
        assert_eq!(rolling_target(8.4, 2.0, 1.0), 12.0);
        assert_eq!(rolling_target(11.6, 9.0, -1.0), 9.0);
        assert_eq!(rolling_target(-0.4, 9.0, -1.0), -1.0);
        assert_eq!(rolling_target(12.0, 2.0, 1.0), 12.0);
    }

    /// Ported from `upstream/tests/number-motion.test.ts`.
    #[test]
    fn finite_interpolation_remains_bounded_across_extreme_values() {
        assert_eq!(mix_number(-f64::MAX, f64::MAX, 0.5), 0.0);
        assert_eq!(mix_number(10.0, 20.0, 1.0), 20.0);
        assert_eq!(mix_number(-0.0, -0.0, 1.0).to_bits(), (-0.0_f64).to_bits());
    }

    /// Ported from `upstream/tests/number-motion.test.ts`.
    #[test]
    fn decimal_stepping_avoids_drift_respects_step_base_and_clamps_bounds() {
        assert_eq!(step_number(Some(0.2), 1, 0.1, None, None), 0.3);
        assert_eq!(
            step_number(Some(9_007_199_254_740_990.0), 1, 1.0, None, None),
            9_007_199_254_740_991.0
        );
        assert_eq!(step_number(Some(1e-90), 1, 1e-90, None, None), 2e-90);
        assert_eq!(step_number(Some(0.3), -1, 0.1, None, None), 0.2);
        assert_eq!(step_number(Some(0.21), 1, 0.1, None, None), 0.3);
        assert_eq!(step_number(Some(0.21), -1, 0.1, None, None), 0.2);
        assert_eq!(step_number(Some(0.3), 1, 0.1, Some(0.0), Some(0.35)), 0.35);
        assert_eq!(step_number(None, 1, 2.0, Some(3.0), Some(9.0)), 3.0);
        assert_eq!(step_number(Some(5.0), -1, 2.0, Some(3.0), Some(9.0)), 3.0);
    }

    /// Ported from `upstream/tests/number-motion.test.ts`.
    #[test]
    fn editing_retains_partial_text_and_preserves_localized_high_precision_values() {
        assert_eq!(parse_number_input("-", "en-US"), None);
        assert_eq!(parse_number_input("1e", "en-US"), None);
        assert_eq!(parse_number_input("", "en-US"), Some(None));
        assert_eq!(parse_number_input("1.250,75", "de-DE"), Some(Some(1250.75)));
        assert_eq!(parse_number_input("١٢٫٥", "ar-EG"), Some(Some(12.5)));
        for value in [-0.0, 1e-30, 1e28, -std::f64::consts::PI, 123456789012345.0] {
            for locale in ["en-US", "de-DE", "ar-EG"] {
                let text = number_input_text(value, locale);
                let parsed = parse_number_input(&text, locale).unwrap().unwrap();
                assert_eq!(
                    parsed.to_bits(),
                    value.to_bits(),
                    "{locale} {value} -> {text}"
                );
            }
        }
    }
}
