//! Exact checked minor-unit money math, draft-preserving price inputs, idempotency submit
//! guards, and composable order/review layout shells.

use crate::{
    attributes::merge,
    ui::{Card, CardContent, CardDescription, CardHeader, CardTitle},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    error::Error,
    fmt,
    str::FromStr,
    sync::atomic::{AtomicU64, Ordering},
};

/// Exact signed integer amount stored in minor units (USD cents).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MoneyCents(pub i64);

impl MoneyCents {
    /// Zero cents (`$0.00`).
    pub const ZERO: Self = Self(0);

    /// Wraps a raw integer cent value.
    #[must_use]
    pub const fn from_cents(cents: i64) -> Self {
        Self(cents)
    }

    /// Returns the raw integer cent value.
    #[must_use]
    pub const fn cents(self) -> i64 {
        self.0
    }

    /// Checked addition of two minor-unit amounts.
    #[must_use]
    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        self.0.checked_add(rhs.0).map(Self)
    }

    /// Checked subtraction of two minor-unit amounts.
    #[must_use]
    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.0.checked_sub(rhs.0).map(Self)
    }

    /// Checked multiplication by an integer quantity.
    #[must_use]
    pub fn checked_mul_qty(self, qty: i64) -> Option<Self> {
        self.0.checked_mul(qty).map(Self)
    }

    /// Formats this value as a USD string (e.g. `1250` -> `"$12.50"`).
    #[must_use]
    pub fn format_usd(self) -> String {
        format_money_cents(self)
    }
}

impl fmt::Display for MoneyCents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&format_money_cents(*self))
    }
}

impl FromStr for MoneyCents {
    type Err = MoneyParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_money_cents(s)
    }
}

/// Failures produced while parsing a dollar amount into [`MoneyCents`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MoneyParseError {
    /// The input was blank after trimming ASCII whitespace.
    Empty,
    /// The input began with a minus sign.
    Negative,
    /// The input ended with a decimal point and no fractional digits.
    IncompleteDecimal,
    /// The fractional part contained more than two digits.
    TooManyDecimals,
    /// The input was not a plain decimal dollar amount.
    InvalidFormat,
    /// The amount overflowed `i64` cents.
    Overflow,
}

impl MoneyParseError {
    /// Actionable message describing the parse failure.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Empty => "Enter a unit price",
            Self::Negative => "Price cannot be negative",
            Self::IncompleteDecimal => "Finish decimal cents (e.g. 12.50)",
            Self::TooManyDecimals => "Use at most two decimal places",
            Self::InvalidFormat => "Enter a valid dollar amount",
            Self::Overflow => "Price is too large",
        }
    }
}

impl fmt::Display for MoneyParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl Error for MoneyParseError {}

/// Failures produced while parsing an integer quantity draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuantityParseError {
    /// The input was blank after trimming ASCII whitespace.
    Empty,
    /// The input contained non-digit characters.
    Invalid,
    /// The parsed quantity fell outside the allowed range.
    OutOfRange,
}

impl QuantityParseError {
    /// Actionable message describing the quantity error.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Empty => "Enter a quantity",
            Self::Invalid => "Quantity must be a whole number",
            Self::OutOfRange => "Quantity is out of range",
        }
    }
}

impl fmt::Display for QuantityParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl Error for QuantityParseError {}

/// Parses a plain decimal dollar string into exact [`MoneyCents`] without floating point math.
pub fn parse_money_cents(raw: &str) -> Result<MoneyCents, MoneyParseError> {
    let trimmed = raw.trim_ascii();
    if trimmed.is_empty() {
        return Err(MoneyParseError::Empty);
    }
    if trimmed.starts_with('-') {
        return Err(MoneyParseError::Negative);
    }
    let body = trimmed.strip_prefix('$').unwrap_or(trimmed);
    if body.ends_with('.') {
        return Err(MoneyParseError::IncompleteDecimal);
    }
    let (whole, fraction) = match body.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (body, None),
    };
    if whole.is_empty() || !whole.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(MoneyParseError::InvalidFormat);
    }
    let frac_digits = match fraction {
        None => "",
        Some(digits) => {
            if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(MoneyParseError::InvalidFormat);
            }
            if digits.len() > 2 {
                return Err(MoneyParseError::TooManyDecimals);
            }
            digits
        }
    };

    let mut whole_dollars = 0i64;
    for byte in whole.bytes() {
        let digit = i64::from(byte - b'0');
        whole_dollars = whole_dollars
            .checked_mul(10)
            .and_then(|value| value.checked_add(digit))
            .ok_or(MoneyParseError::Overflow)?;
    }
    let dollars_cents = whole_dollars
        .checked_mul(100)
        .ok_or(MoneyParseError::Overflow)?;
    let frac_cents = match frac_digits.as_bytes() {
        [] => 0,
        [first] => i64::from(*first - b'0') * 10,
        [first, second, ..] => i64::from(*first - b'0') * 10 + i64::from(*second - b'0'),
    };
    dollars_cents
        .checked_add(frac_cents)
        .map(MoneyCents)
        .ok_or(MoneyParseError::Overflow)
}

/// Formats exact [`MoneyCents`] as a dollar string (`1250` becomes `"$12.50"`).
#[must_use]
pub fn format_money_cents(amount: MoneyCents) -> String {
    let abs = amount.0.unsigned_abs();
    let dollars = abs / 100;
    let remainder = abs % 100;
    if amount.0 < 0 {
        format!("-${dollars}.{remainder:02}")
    } else {
        format!("${dollars}.{remainder:02}")
    }
}

/// Computes basis-point tax, rounding half cents away from zero.
pub fn compute_bps_tax(subtotal: MoneyCents, tax_bps: i64) -> Result<MoneyCents, MoneyParseError> {
    let product = i128::from(subtotal.0)
        .checked_mul(i128::from(tax_bps))
        .ok_or(MoneyParseError::Overflow)?;
    let abs_tax = product
        .unsigned_abs()
        .checked_add(5_000)
        .ok_or(MoneyParseError::Overflow)?
        / 10_000;
    let signed_abs = i128::try_from(abs_tax).map_err(|_| MoneyParseError::Overflow)?;
    let signed_tax = if product < 0 {
        signed_abs.checked_neg().ok_or(MoneyParseError::Overflow)?
    } else {
        signed_abs
    };
    i64::try_from(signed_tax)
        .map(MoneyCents)
        .map_err(|_| MoneyParseError::Overflow)
}

/// Parses a whole-number quantity constrained to `min..=max`.
pub fn parse_quantity_in_range(raw: &str, min: i64, max: i64) -> Result<i64, QuantityParseError> {
    let trimmed = raw.trim_ascii();
    if trimmed.is_empty() {
        return Err(QuantityParseError::Empty);
    }
    if !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(QuantityParseError::Invalid);
    }
    let quantity = trimmed
        .parse::<i64>()
        .map_err(|_| QuantityParseError::OutOfRange)?;
    if (min..=max).contains(&quantity) {
        Ok(quantity)
    } else {
        Err(QuantityParseError::OutOfRange)
    }
}

/// Exact integer totals for an order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OrderTotals {
    /// Sum of committed line totals.
    pub subtotal: MoneyCents,
    /// Basis-point tax rounded to nearest, with ties away from zero.
    pub tax: MoneyCents,
    /// Subtotal plus tax.
    pub total: MoneyCents,
}

/// Computes exact order totals from `(quantity, unit_price)` pairs and `tax_bps`.
pub fn compute_order_totals<I>(lines: I, tax_bps: i64) -> Result<OrderTotals, MoneyParseError>
where
    I: IntoIterator<Item = (i64, MoneyCents)>,
{
    let mut sum = 0i128;
    for (qty, unit) in lines {
        let line = i128::from(qty)
            .checked_mul(i128::from(unit.0))
            .ok_or(MoneyParseError::Overflow)?;
        sum = sum.checked_add(line).ok_or(MoneyParseError::Overflow)?;
    }
    let subtotal = MoneyCents(i64::try_from(sum).map_err(|_| MoneyParseError::Overflow)?);
    let tax = compute_bps_tax(subtotal, tax_bps)?;
    let total = subtotal.checked_add(tax).ok_or(MoneyParseError::Overflow)?;
    Ok(OrderTotals {
        subtotal,
        tax,
        total,
    })
}

/// Separates raw editable decimal text from committed [`MoneyCents`] so live quotes never clobber
/// in-progress user edits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftMoneyInput {
    /// Current raw input text as typed by the user.
    pub draft: String,
    /// Last successfully parsed minor-unit value.
    pub committed: MoneyCents,
    /// Whether the user has taken manual ownership of this input.
    pub manually_edited: bool,
    /// Current validation error for `draft`, if invalid or incomplete.
    pub error: Option<MoneyParseError>,
}

impl DraftMoneyInput {
    /// Initializes a draft synced to `committed`.
    #[must_use]
    pub fn from_committed(committed: MoneyCents) -> Self {
        Self {
            draft: format_money_cents(committed),
            committed,
            manually_edited: false,
            error: None,
        }
    }

    /// Applies user input text, keeping partial/invalid drafts without overwriting `committed`.
    pub fn edit(&mut self, raw: &str) {
        self.draft = raw.to_string();
        self.manually_edited = true;
        match parse_money_cents(raw) {
            Ok(cents) => {
                self.committed = cents;
                self.error = None;
            }
            Err(err) => self.error = Some(err),
        }
    }

    /// Applies an external quote update only when the user has not manually edited the draft.
    pub fn apply_external_quote(&mut self, quote: MoneyCents) {
        if !self.manually_edited {
            self.committed = quote;
            self.draft = format_money_cents(quote);
            self.error = None;
        }
    }

    /// Resets manual ownership and synchronizes draft text and committed cents to `quote`.
    pub fn sync_to(&mut self, quote: MoneyCents) {
        self.manually_edited = false;
        self.committed = quote;
        self.draft = format_money_cents(quote);
        self.error = None;
    }

    /// Returns `true` when the raw draft currently parses without error.
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        self.error.is_none()
    }
}

static NEXT_ATTEMPT: AtomicU64 = AtomicU64::new(1);

/// Identifies one in-flight request, including across guards with the same key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SubmitAttempt(u64);

impl SubmitAttempt {
    /// Returns the process-local identifier for this request.
    #[must_use]
    pub const fn id(self) -> u64 {
        self.0
    }
}

/// Outcome of attempting to submit through [`SubmitGuard`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubmitOutcome {
    /// Submission accepted for this idempotency key.
    Accepted {
        /// Stable receipt identifier for the committed submission.
        receipt: String,
    },
    /// Rejected because another submission for this key is currently in flight.
    BlockedInFlight,
    /// The attempt was aborted or does not own this guard's active request.
    RejectedStaleAttempt,
    /// Rejected because this key already committed and returned its receipt.
    BlockedDuplicate {
        /// Original committed receipt identifier.
        receipt: String,
    },
}

/// Idempotency and duplicate-submit lock for order submission flows.
#[derive(Debug, PartialEq, Eq)]
pub struct SubmitGuard {
    idempotency_key: String,
    active_attempt: Option<SubmitAttempt>,
    committed_receipt: Option<String>,
    submit_count: u32,
    blocked_duplicates: u32,
}

impl SubmitGuard {
    /// Creates a guard with an explicit idempotency key.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            active_attempt: None,
            committed_receipt: None,
            submit_count: 0,
            blocked_duplicates: 0,
        }
    }

    /// Creates a guard using a formatted `{prefix}-{sequence:04}` idempotency key.
    #[must_use]
    pub fn with_sequence(prefix: &str, sequence: u32) -> Self {
        Self::new(format!("{prefix}-{sequence:04}"))
    }

    /// Stable key shared by retries of the same order.
    #[must_use]
    pub fn idempotency_key(&self) -> &str {
        &self.idempotency_key
    }

    /// Whether a request is awaiting completion.
    #[must_use]
    pub const fn is_in_flight(&self) -> bool {
        self.active_attempt.is_some()
    }

    /// Receipt of the accepted submission, if committed.
    #[must_use]
    pub fn committed_receipt(&self) -> Option<&str> {
        self.committed_receipt.as_deref()
    }

    /// Number of accepted submissions (at most one per guard).
    #[must_use]
    pub const fn submit_count(&self) -> u32 {
        self.submit_count
    }

    /// Number of blocked duplicate or concurrent requests.
    #[must_use]
    pub const fn blocked_duplicates(&self) -> u32 {
        self.blocked_duplicates
    }

    /// Starts a request and returns the token required to commit or abort it.
    pub fn begin(&mut self) -> Result<SubmitAttempt, SubmitOutcome> {
        if let Some(receipt) = &self.committed_receipt {
            self.blocked_duplicates += 1;
            return Err(SubmitOutcome::BlockedDuplicate {
                receipt: receipt.clone(),
            });
        }
        if self.is_in_flight() {
            self.blocked_duplicates += 1;
            return Err(SubmitOutcome::BlockedInFlight);
        }
        let attempt = SubmitAttempt(NEXT_ATTEMPT.fetch_add(1, Ordering::Relaxed));
        self.active_attempt = Some(attempt);
        Ok(attempt)
    }

    /// Completes an in-flight submission and records its receipt.
    pub fn commit(&mut self, attempt: SubmitAttempt, receipt: impl Into<String>) -> SubmitOutcome {
        if let Some(original) = &self.committed_receipt {
            self.blocked_duplicates += 1;
            return SubmitOutcome::BlockedDuplicate {
                receipt: original.clone(),
            };
        }
        if self.active_attempt != Some(attempt) {
            return SubmitOutcome::RejectedStaleAttempt;
        }
        let receipt = receipt.into();
        self.committed_receipt = Some(receipt.clone());
        self.submit_count += 1;
        self.active_attempt = None;
        SubmitOutcome::Accepted { receipt }
    }

    /// Releases the lock only if this request is still active.
    pub fn abort(&mut self, attempt: SubmitAttempt) -> bool {
        if self.active_attempt != Some(attempt) {
            return false;
        }
        self.active_attempt = None;
        true
    }

    /// Synchronous begin-and-commit helper for deterministic submission handlers.
    pub fn attempt_commit(&mut self, receipt: impl Into<String>) -> SubmitOutcome {
        match self.begin() {
            Ok(attempt) => self.commit(attempt, receipt),
            Err(blocked) => blocked,
        }
    }
}

/// Two-column responsive order shell with optional toolbar and sticky summary column.
#[component]
pub fn OrderLayoutShell(
    /// Optional top toolbar slot (e.g. quote tick badge, catalog picker).
    #[props(default)]
    toolbar: Option<Element>,
    /// Optional summary card rendered in the trailing column.
    #[props(default)]
    summary: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-block-stack"
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            {toolbar}
            div { class: "v-block-order-grid",
                {children}
                {summary}
            }
        }
    }
}

/// Card displaying exact formatted subtotal, tax, and grand total rows with optional footer slot.
#[component]
pub fn OrderTotalsCard(
    /// Exact integer order totals.
    totals: OrderTotals,
    /// Card heading.
    #[props(default = "Order totals".to_string(), into)]
    title: String,
    /// Optional supporting description.
    #[props(default, into)]
    description: Option<String>,
    /// Label for the subtotal row.
    #[props(default = "Subtotal".to_string(), into)]
    subtotal_label: String,
    /// Label for the tax row.
    #[props(default = "Tax".to_string(), into)]
    tax_label: String,
    /// Label for the grand total row.
    #[props(default = "Total".to_string(), into)]
    total_label: String,
    /// Optional `data-testid` prefix producing `{prefix}-subtotal`, `{prefix}-tax`, `{prefix}-total`.
    #[props(default, into)]
    test_id_prefix: Option<String>,
    /// Optional footer slot (validation alert, primary action button).
    #[props(default)]
    footer: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        class: "v-block-card"
    });
    let rows = totals_list(
        totals,
        &subtotal_label,
        &tax_label,
        &total_label,
        test_id_prefix.as_deref(),
    );
    rsx! {
        Card { attributes: merge(vec![base, attributes]),
            CardHeader {
                CardTitle { "{title}" }
                if let Some(description) = description {
                    CardDescription { "{description}" }
                }
            }
            CardContent { class: "v-block-stack",
                {rows}
                {footer}
            }
        }
    }
}

/// Review confirmation card pairing line-item children with exact totals and action buttons.
#[component]
pub fn OrderReviewCard(
    /// Review heading.
    #[props(default = "Review order".to_string(), into)]
    title: String,
    /// Optional supporting description.
    #[props(default, into)]
    description: Option<String>,
    /// Exact integer order totals.
    totals: OrderTotals,
    /// Label for the subtotal row.
    #[props(default = "Subtotal".to_string(), into)]
    subtotal_label: String,
    /// Label for the tax row.
    #[props(default = "Tax".to_string(), into)]
    tax_label: String,
    /// Label for the grand total row.
    #[props(default = "Total".to_string(), into)]
    total_label: String,
    /// Optional `data-testid` prefix producing `{prefix}-subtotal`, `{prefix}-tax`, `{prefix}-total`.
    #[props(default, into)]
    test_id_prefix: Option<String>,
    /// Optional actions row rendered below the totals (Edit back / Place order).
    #[props(default)]
    actions: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-block-card"
    });
    let rows = totals_list(
        totals,
        &subtotal_label,
        &tax_label,
        &total_label,
        test_id_prefix.as_deref(),
    );
    rsx! {
        Card { attributes: merge(vec![base, attributes]),
            CardHeader {
                CardTitle { "{title}" }
                if let Some(description) = description {
                    CardDescription { "{description}" }
                }
            }
            CardContent { class: "v-block-stack",
                {children}
                {rows}
                {actions}
            }
        }
    }
}

fn totals_list(
    totals: OrderTotals,
    subtotal: &str,
    tax: &str,
    total: &str,
    prefix: Option<&str>,
) -> Element {
    rsx! {
        div { class: "v-block-totals-list",
            for (suffix, label, amount) in [("subtotal", subtotal, totals.subtotal), ("tax", tax, totals.tax), ("total", total, totals.total)] {
                div {
                    key: "{suffix}",
                    class: "v-block-totals-row",
                    class: if suffix == "total" { "v-block-totals-row--grand" },
                    span { "{label}" }
                    strong { "data-testid": prefix.map(|p| format!("{p}-{suffix}")), "{amount}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_round_trips_and_checks_arithmetic() {
        for (raw, cents) in [
            ("$8.75", 875),
            (" 12.5 ", 1250),
            ("12", 1200),
            ("12.05", 1205),
            ("000.01", 1),
        ] {
            let amount = MoneyCents::from_cents(cents);
            assert_eq!(raw.parse(), Ok(amount));
            assert_eq!(amount.cents(), cents);
            assert_eq!(parse_money_cents(&amount.format_usd()), Ok(amount));
        }
        let max = MoneyCents(i64::MAX);
        let min = MoneyCents(i64::MIN);
        assert_eq!(parse_money_cents(&max.to_string()), Ok(max));
        assert_eq!(format_money_cents(min), "-$92233720368547758.08");
        assert_eq!(MoneyCents::ZERO.to_string(), "$0.00");
        assert_eq!(max.checked_add(MoneyCents(1)), None);
        assert_eq!(min.checked_sub(MoneyCents(1)), None);
        assert_eq!(min.checked_mul_qty(-1), None);
        assert_eq!(MoneyCents(125).checked_mul_qty(3), Some(MoneyCents(375)));
    }

    #[test]
    fn invalid_money_distinguishes_partial_drafts_and_overflow() {
        use MoneyParseError::*;
        for (raw, error) in [
            ("", Empty),
            (" \t", Empty),
            ("-1.00", Negative),
            ("12.", IncompleteDecimal),
            ("12.345", TooManyDecimals),
            ("12.3.4", InvalidFormat),
            ("abc", InvalidFormat),
            ("$", InvalidFormat),
            ("１２", InvalidFormat),
            ("+1", InvalidFormat),
            ("9223372036854775807", Overflow),
            ("92233720368547758.08", Overflow),
            ("99999999999999999999", Overflow),
        ] {
            assert_eq!(parse_money_cents(raw), Err(error), "{raw}");
        }
    }

    #[test]
    fn quantity_checks_digits_and_inclusive_bounds() {
        use QuantityParseError::*;
        for (raw, result) in [
            (" 2 ", Ok(2)),
            ("003", Ok(3)),
            ("1", Err(OutOfRange)),
            ("4", Err(OutOfRange)),
            ("", Err(Empty)),
            ("+2", Err(Invalid)),
            ("２", Err(Invalid)),
            ("2.0", Err(Invalid)),
            ("9223372036854775808", Err(OutOfRange)),
        ] {
            assert_eq!(parse_quantity_in_range(raw, 2, 3), result);
        }
    }

    #[test]
    fn tax_rounds_once_and_checks_signed_extremes() {
        assert_eq!(
            compute_bps_tax(MoneyCents(-10_000), 100),
            Ok(MoneyCents(-100))
        );
        assert_eq!(compute_bps_tax(MoneyCents(-200), 825), Ok(MoneyCents(-17)));
        assert_eq!(compute_bps_tax(MoneyCents(200), -825), Ok(MoneyCents(-17)));
        assert_eq!(compute_bps_tax(MoneyCents(-199), 825), Ok(MoneyCents(-16)));
        assert_eq!(
            compute_bps_tax(MoneyCents(i64::MIN), 10_000),
            Ok(MoneyCents(i64::MIN))
        );
        assert_eq!(compute_bps_tax(MoneyCents(199), 825), Ok(MoneyCents(16)));
        assert_eq!(compute_bps_tax(MoneyCents(200), 825), Ok(MoneyCents(17)));
        assert_eq!(compute_bps_tax(MoneyCents(-200), -825), Ok(MoneyCents(17)));
        assert_eq!(
            compute_bps_tax(MoneyCents(i64::MAX), 10_000),
            Ok(MoneyCents(i64::MAX))
        );
        for (subtotal, rate) in [
            (i64::MIN, -10_000),
            (i64::MIN, i64::MAX),
            (i64::MAX, i64::MIN),
            (i64::MIN, i64::MIN),
        ] {
            assert_eq!(
                compute_bps_tax(MoneyCents(subtotal), rate),
                Err(MoneyParseError::Overflow)
            );
        }
    }

    #[test]
    fn totals_check_accumulator_subtotal_tax_and_grand_total() {
        assert_eq!(compute_order_totals([], 825), Ok(OrderTotals::default()));
        assert_eq!(
            compute_order_totals([(1, MoneyCents(100)), (2, MoneyCents(50))], 825),
            Ok(OrderTotals {
                subtotal: MoneyCents(200),
                tax: MoneyCents(17),
                total: MoneyCents(217)
            })
        );
        let max = MoneyCents(i64::MAX);
        for result in [
            compute_order_totals([(i64::MAX, max); 3], 0),
            compute_order_totals([(2, max)], 0),
            compute_order_totals([(1, max)], 10_001),
            compute_order_totals([(1, max)], 1),
        ] {
            assert_eq!(result, Err(MoneyParseError::Overflow));
        }
    }

    #[test]
    fn external_quotes_wait_for_explicit_sync_after_manual_edits() {
        let mut input = DraftMoneyInput::from_committed(MoneyCents(100));
        input.apply_external_quote(MoneyCents(200));
        input.edit("12.");
        input.apply_external_quote(MoneyCents(300));
        assert_eq!(input.draft, "12.");
        assert_eq!(input.committed, MoneyCents(200));
        assert_eq!(input.error, Some(MoneyParseError::IncompleteDecimal));
        assert!(!input.is_valid());
        input.edit("12.5");
        input.apply_external_quote(MoneyCents(400));
        assert_eq!(input.committed, MoneyCents(1250));
        assert!(input.is_valid());
        input.edit("oops");
        input.sync_to(MoneyCents(400));
        assert_eq!(input, DraftMoneyInput::from_committed(MoneyCents(400)));
    }

    #[test]
    fn stale_attempts_cannot_commit_or_cancel_another_request() {
        let mut guard = SubmitGuard::new("same-key");
        let stale = guard.begin().unwrap();
        assert!(guard.abort(stale));
        assert_eq!(
            guard.commit(stale, "late"),
            SubmitOutcome::RejectedStaleAttempt
        );
        assert!(!guard.is_in_flight());
        let active = guard.begin().unwrap();
        let foreign = SubmitGuard::new("same-key").begin().unwrap();
        for attempt in [stale, foreign] {
            assert_ne!(active.id(), attempt.id());
            assert_eq!(
                guard.commit(attempt, "wrong"),
                SubmitOutcome::RejectedStaleAttempt
            );
            assert!(!guard.abort(attempt));
            assert!(guard.is_in_flight());
            assert_eq!(guard.committed_receipt(), None);
            assert_eq!(guard.submit_count(), 0);
        }
        assert!(matches!(
            guard.commit(active, "right"),
            SubmitOutcome::Accepted { .. }
        ));
        assert_eq!(guard.committed_receipt(), Some("right"));
    }

    #[test]
    fn submit_lock_allows_retry_after_abort_and_preserves_first_receipt() {
        let mut guard = SubmitGuard::with_sequence("ord-3a", 1);
        assert_eq!(guard.idempotency_key(), "ord-3a-0001");
        let first = guard.begin().unwrap();
        assert_eq!(
            guard.attempt_commit("retry"),
            SubmitOutcome::BlockedInFlight
        );
        assert!(guard.abort(first));
        let second = guard.begin().unwrap();
        assert_eq!(
            guard.commit(second, "original"),
            SubmitOutcome::Accepted {
                receipt: "original".into()
            }
        );
        let duplicate = SubmitOutcome::BlockedDuplicate {
            receipt: "original".into(),
        };
        assert_eq!(guard.attempt_commit("retry"), duplicate);
        assert_eq!(guard.commit(first, "late"), duplicate);
        assert_eq!(guard.submit_count(), 1);
        assert_eq!(guard.blocked_duplicates(), 3);
        assert!(!guard.is_in_flight());
        assert_eq!(guard.committed_receipt(), Some("original"));
        assert!(matches!(
            SubmitGuard::new("new").attempt_commit("ok"),
            SubmitOutcome::Accepted { .. }
        ));
    }

    #[test]
    fn order_cards_share_prefixed_exact_totals() {
        let mut dom = VirtualDom::new(|| {
            let totals = OrderTotals {
                subtotal: MoneyCents(200),
                tax: MoneyCents(17),
                total: MoneyCents(217),
            };
            rsx! {
                OrderLayoutShell {
                    toolbar: rsx! { "Catalog" },
                    summary: rsx! { OrderTotalsCard { totals, test_id_prefix: "edit", footer: rsx! { "Continue" } } },
                    OrderReviewCard { totals, test_id_prefix: "review", actions: rsx! { "Submit" }, "Lines" }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for part in [
            "Catalog",
            "Continue",
            "Submit",
            "Lines",
            "v-block-order-grid",
        ] {
            assert!(html.contains(part), "missing {part} in {html}");
        }
        for prefix in ["edit", "review"] {
            for (suffix, value) in [("subtotal", "$2.00"), ("tax", "$0.17"), ("total", "$2.17")] {
                let part = format!("data-testid=\"{prefix}-{suffix}\">{value}</strong>");
                assert!(html.contains(&part), "missing {part} in {html}");
            }
        }
    }
}
