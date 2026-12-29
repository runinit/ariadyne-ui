//! Order reference workflow exercising exact integer money arithmetic, live market quotes,
//! partial-draft preservation, and idempotent submission.

use ariadyne_ui::blocks::order::{
    DraftMoneyInput, MoneyCents, MoneyParseError, OrderLayoutShell, OrderReviewCard, OrderTotals,
    OrderTotalsCard, QuantityParseError, SubmitGuard, SubmitOutcome, compute_order_totals,
    format_money_cents, parse_quantity_in_range,
};
use ariadyne_ui::ui::{
    Alert, AlertBody, AlertDescription, AlertTitle, AlertVariant, Badge, BadgeSize, BadgeVariant,
    Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription, CardHeader, CardTitle,
    Input, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, SurfaceStyle,
};
use dioxus::prelude::*;

/// Sales tax rate in integer basis points (8.25%).
pub(crate) const TAX_BPS: i64 = 825;

fn parse_quantity(raw: &str) -> Result<i64, QuantityParseError> {
    parse_quantity_in_range(raw, 1, 9999)
}

fn quantity_message(error: QuantityParseError) -> &'static str {
    match error {
        QuantityParseError::OutOfRange => "Quantity must be between 1 and 9999",
        _ => error.message(),
    }
}

/// One selectable item in the order workflow catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CatalogItem {
    /// Stable identifier used as the select value.
    pub(crate) sku: &'static str,
    /// Human-readable product name.
    pub(crate) name: &'static str,
    /// Market unit price in exact integer cents.
    pub(crate) unit_cents: i64,
}

/// The four deterministic catalog items offered by the order workflow.
pub(crate) const CATALOG: [CatalogItem; 4] = [
    CatalogItem {
        sku: "sku-paper-pack",
        name: "Archival paper pack",
        unit_cents: 1250,
    },
    CatalogItem {
        sku: "sku-ink-set",
        name: "Pigment ink set",
        unit_cents: 2400,
    },
    CatalogItem {
        sku: "sku-binding-clips",
        name: "Brass binding clips",
        unit_cents: 875,
    },
    CatalogItem {
        sku: "sku-folio-case",
        name: "Linen folio case",
        unit_cents: 4200,
    },
];

/// Looks up a catalog item by its stable SKU.
pub(crate) fn catalog_item(sku: &str) -> Option<CatalogItem> {
    CATALOG.iter().copied().find(|item| item.sku == sku)
}

/// Editable draft row for one order line, keeping raw input separate from committed cents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OrderLineDraft {
    /// Stable line identity used as the keyed-list key.
    pub(crate) id: u32,
    /// Catalog SKU of the line.
    pub(crate) sku: String,
    /// Display name of the catalog item.
    pub(crate) name: String,
    /// Current market unit price in exact cents.
    pub(crate) market_cents: i64,
    /// Raw quantity input text.
    pub(crate) qty_draft: String,
    /// Last valid quantity in `1..=9999`.
    pub(crate) committed_qty: i64,
    /// Editable price and its last valid value.
    pub(crate) price: DraftMoneyInput,
    /// Validation error for the current quantity draft, if any.
    pub(crate) qty_error: Option<QuantityParseError>,
}

/// Builds a line draft from a catalog item with a valid initial quantity and market price.
pub(crate) fn draft_from_catalog(id: u32, item: CatalogItem, qty: i64) -> OrderLineDraft {
    OrderLineDraft {
        id,
        sku: item.sku.to_string(),
        name: item.name.to_string(),
        market_cents: item.unit_cents,
        qty_draft: qty.to_string(),
        committed_qty: qty,
        price: DraftMoneyInput::from_committed(MoneyCents(item.unit_cents)),
        qty_error: None,
    }
}

/// Builds the two starter lines shown when an order workflow mounts or resets.
fn initial_lines() -> Vec<OrderLineDraft> {
    vec![
        draft_from_catalog(0, CATALOG[0], 2),
        draft_from_catalog(1, CATALOG[1], 1),
    ]
}

/// Applies a raw unit-price draft: always keeps the text, commits only valid cents, and keeps the
/// previous committed price while the draft is incomplete or invalid.
pub(crate) fn edit_line_price(line: &mut OrderLineDraft, raw: &str) {
    line.price.edit(raw);
}

/// Applies a raw quantity draft: always keeps the text and commits only valid quantities.
pub(crate) fn edit_line_qty(line: &mut OrderLineDraft, raw: &str) {
    line.qty_draft = raw.to_string();
    match parse_quantity(raw) {
        Ok(quantity) => {
            line.committed_qty = quantity;
            line.qty_error = None;
        }
        Err(error) => {
            line.qty_error = Some(error);
        }
    }
}

/// Drops manual price control and resyncs the draft and committed price to the market quote.
pub(crate) fn sync_line_to_market(line: &mut OrderLineDraft) {
    line.price.sync_to(MoneyCents(line.market_cents));
}

/// Deterministic market delta cycle in exact cents.
const MARKET_TICK_DELTAS: [i64; 3] = [75, 125, -50];

/// Advances every line's market quote by a deterministic tick and refreshes unedited drafts.
///
/// Lines with manual price edits keep both their raw draft text and committed price intact.
pub(crate) fn apply_market_price_tick(lines: &mut [OrderLineDraft], tick: u32) {
    for (index, line) in lines.iter_mut().enumerate() {
        let slot = index.wrapping_add(tick as usize) % MARKET_TICK_DELTAS.len();
        let delta = MARKET_TICK_DELTAS[slot];
        line.market_cents = line.market_cents.saturating_add(delta).max(100);
        line.price
            .apply_external_quote(MoneyCents(line.market_cents));
    }
}

fn compute_totals(lines: &[OrderLineDraft]) -> Result<OrderTotals, MoneyParseError> {
    compute_order_totals(
        lines
            .iter()
            .map(|line| (line.committed_qty, line.price.committed)),
        TAX_BPS,
    )
}

fn attempt_submit(guard: &mut SubmitGuard, totals: &OrderTotals) -> SubmitOutcome {
    guard.attempt_commit(format!(
        "rcpt-{}-{}",
        guard.idempotency_key,
        totals.total.cents()
    ))
}

/// Current step of the order workflow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum OrderStage {
    /// Editable line drafts and live totals.
    #[default]
    Edit,
    /// Line-by-line confirmation before submitting.
    Review,
    /// Committed receipt and duplicate-submit verification.
    Submitted,
}

/// Returns a line-specific validation message when any draft is invalid.
fn validation_message(lines: &[OrderLineDraft]) -> Option<String> {
    for (index, line) in lines.iter().enumerate() {
        let label = format!("Line {} ({})", index + 1, line.name);
        if let Some(error) = line.price.error {
            return Some(format!(
                "{label}: {} for draft \"{}\". Fix the unit price or choose Sync to market.",
                error.message(),
                line.price.draft
            ));
        }
        if let Some(error) = line.qty_error {
            return Some(format!(
                "{label}: {} for draft \"{}\". Enter a quantity from 1 to 9999.",
                quantity_message(error),
                line.qty_draft
            ));
        }
    }
    None
}

/// Order reference workflow with exact integer money, market ticks, and idempotent submit.
#[component]
pub(crate) fn OrderWorkflow(cut_primary: ReadSignal<bool>) -> Element {
    let mut lines = use_signal(initial_lines);
    let mut next_line_id = use_signal(|| 2u32);
    let mut selected_sku = use_signal(|| Some(CATALOG[0].sku.to_string()));
    let mut tick = use_signal(|| 0u32);
    let mut stage = use_signal(|| OrderStage::Edit);
    let mut order_seq = use_signal(|| 1u32);
    let mut guard = use_signal(|| SubmitGuard::with_sequence("ord-3a", 1));
    let mut review_error = use_signal(|| None::<String>);

    let current_stage = stage();
    let current_tick = tick();
    let current_lines = lines.read().clone();
    let totals = compute_totals(&current_lines).unwrap_or_default();
    let current_sku = selected_sku().unwrap_or_default();
    let selected_label =
        catalog_item(&current_sku).map_or_else(String::new, |item| item.name.to_string());
    let review_error_text = review_error();
    let guard_state = guard();
    let primary_surface = cut_primary().then(|| SurfaceStyle::cut_diagonal(8.0));
    let receipt_text = guard_state.committed_receipt.clone().unwrap_or_default();
    let blocked_count = guard_state.blocked_duplicates;
    let blocked_label = format!("{blocked_count} blocked");
    let show_duplicate_notice = blocked_count > 0;
    let idempotency_key = guard_state.idempotency_key.clone();
    let submit_count = guard_state.submit_count;
    let charged_total_display = format_money_cents(totals.total);

    rsx! {
        div { class: "wf-stack", "data-testid": "order-workflow",
            div { class: "wf-toolbar",
                div { class: "wf-row",
                    Badge {
                        "data-testid": "order-tick-badge",
                        variant: BadgeVariant::Cream,
                        size: BadgeSize::Sm,
                        "Quote tick {current_tick}"
                    }
                }
                Button {
                    "data-testid": "order-price-tick",
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::Sm,
                    onclick: move |_| {
                        let next_tick = tick().wrapping_add(1);
                        apply_market_price_tick(&mut lines.write(), next_tick);
                        tick.set(next_tick);
                    },
                    "Simulate price tick"
                }
            }

            if current_stage == OrderStage::Edit {
                OrderLayoutShell {
                    toolbar: rsx! {
                        div { class: "wf-toolbar",
                            div { class: "wf-row",
                                Select {
                                    value: Some(current_sku.clone()),
                                    on_value_change: move |next: String| selected_sku.set(Some(next)),
                                    SelectTrigger {
                                        "data-testid": "order-catalog-select",
                                        aria_label: "Catalog item",
                                        SelectValue {
                                            placeholder: "Select catalog item",
                                            "{selected_label}"
                                        }
                                    }
                                    SelectContent {
                                        for item in CATALOG.iter() {
                                            SelectItem {
                                                key: "{item.sku}",
                                                value: item.sku.to_string(),
                                                text_value: item.name.to_string(),
                                                "{item.name} — {format_money_cents(MoneyCents(item.unit_cents))}"
                                            }
                                        }
                                    }
                                }
                                Button {
                                    "data-testid": "order-add-item",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| {
                                        let sku = selected_sku().unwrap_or_default();
                                        if let Some(item) = catalog_item(&sku) {
                                            let id = next_line_id();
                                            next_line_id.set(id.wrapping_add(1));
                                            lines.write().push(draft_from_catalog(id, item, 1));
                                            review_error.set(None);
                                        }
                                    },
                                    "Add item"
                                }
                            }
                        }
                    },
                    summary: rsx! {
                        OrderTotalsCard {
                            totals,
                            description: "8.25% sales tax applied with exact integer cents.",
                            tax_label: "Sales tax (8.25%)",
                            test_id_prefix: "order",
                            footer: rsx! {
                                if let Some(message) = review_error_text.clone() {
                                    Alert {
                                        variant: AlertVariant::Danger,
                                        "data-testid": "order-review-error",
                                        AlertBody {
                                            AlertTitle { "Order needs attention" }
                                            AlertDescription { "{message}" }
                                        }
                                    }
                                }
                                Button {
                                    "data-testid": "order-review-btn",
                                    variant: ButtonVariant::Accent,
                                    full_width: true,
                                    surface: primary_surface,
                                    onclick: move |_| {
                                        let current = lines();
                                        let line_issue = validation_message(&current);
                                        let computed = compute_totals(&current);
                                        match line_issue {
                                            Some(message) => review_error.set(Some(message)),
                                            None => match computed {
                                                Err(error) => {
                                                    review_error.set(Some(error.message().to_string()))
                                                }
                                                Ok(_) => {
                                                    review_error.set(None);
                                                    stage.set(OrderStage::Review);
                                                }
                                            },
                                        }
                                    },
                                    "Review order"
                                }
                            },
                        }
                    },
                    div { class: "wf-stack", "data-testid": "order-lines",
                        for (idx, line) in current_lines.iter().enumerate() {
                            {
                                let line_id = line.id;
                                let line_name = line.name.clone();
                                let line_sku = line.sku.clone();
                                let market_display = format_money_cents(MoneyCents(line.market_cents));
                                let price_draft = line.price.draft.clone();
                                let qty_draft = line.qty_draft.clone();
                                let price_error_text = line.price.error.map(MoneyParseError::message);
                                let qty_error_text = line.qty_error.map(quantity_message);
                                let price_invalid = price_error_text.is_some();
                                let qty_invalid = qty_error_text.is_some();
                                let price_edited = line.price.manually_edited;
                                let line_total_display = format_money_cents(MoneyCents(line.price.committed.cents().saturating_mul(line.committed_qty)));
                                let can_remove = current_lines.len() > 1;
                                let price_input_id = format!("wf-order-price-{idx}");
                                let qty_input_id = format!("wf-order-qty-{idx}");
                                let price_test_id = format!("order-price-input-{idx}");
                                let qty_test_id = format!("order-qty-input-{idx}");
                                let sync_test_id = format!("order-sync-market-{idx}");
                                let price_error_test_id = format!("order-price-error-{idx}");
                                let qty_error_test_id = format!("order-qty-error-{idx}");
                                rsx! {
                                    div { key: "{line_id}", class: "wf-order-line", "data-testid": "order-line",
                                        div { class: "wf-row-between",
                                            div { class: "wf-stack",
                                                strong { "{line_name}" }
                                                span { class: "wf-status-line", "{line_sku}" }
                                            }
                                            div { class: "wf-row",
                                                if price_edited {
                                                    Badge {
                                                        variant: BadgeVariant::YellowSoft,
                                                        size: BadgeSize::Sm,
                                                        "Custom draft"
                                                    }
                                                }
                                                span { class: "wf-status-line wf-tabular", "Market: {market_display}" }
                                                if can_remove {
                                                    Button {
                                                        "data-testid": format!("order-remove-{idx}"),
                                                        variant: ButtonVariant::Ghost,
                                                        size: ButtonSize::Sm,
                                                        onclick: move |_| {
                                                            lines.write().retain(|entry| entry.id != line_id);
                                                            review_error.set(None);
                                                        },
                                                        "Remove"
                                                    }
                                                }
                                            }
                                        }
                                        div { class: "wf-order-line-inputs",
                                            div { class: "wf-stack",
                                                label { r#for: "{price_input_id}", class: "wf-status-line", "Unit price" }
                                                Input {
                                                    id: "{price_input_id}",
                                                    "data-testid": "{price_test_id}",
                                                    value: Some(price_draft.clone()),
                                                    inputmode: "decimal",
                                                    aria_invalid: price_invalid.then_some("true"),
                                                    oninput: move |event: FormEvent| {
                                                        let raw = event.value();
                                                        let mut all = lines.write();
                                                        if let Some(entry) = all.get_mut(idx) {
                                                            edit_line_price(entry, &raw);
                                                        }
                                                        review_error.set(None);
                                                    }
                                                }
                                                if let Some(message) = price_error_text {
                                                    p {
                                                        class: "wf-inline-error",
                                                        "data-testid": "{price_error_test_id}",
                                                        "{message}"
                                                    }
                                                }
                                            }
                                            div { class: "wf-stack",
                                                label { r#for: "{qty_input_id}", class: "wf-status-line", "Quantity" }
                                                Input {
                                                    id: "{qty_input_id}",
                                                    "data-testid": "{qty_test_id}",
                                                    value: Some(qty_draft.clone()),
                                                    inputmode: "numeric",
                                                    aria_invalid: qty_invalid.then_some("true"),
                                                    oninput: move |event: FormEvent| {
                                                        let raw = event.value();
                                                        let mut all = lines.write();
                                                        if let Some(entry) = all.get_mut(idx) {
                                                            edit_line_qty(entry, &raw);
                                                        }
                                                        review_error.set(None);
                                                    }
                                                }
                                                if let Some(message) = qty_error_text {
                                                    p {
                                                        class: "wf-inline-error",
                                                        "data-testid": "{qty_error_test_id}",
                                                        "{message}"
                                                    }
                                                }
                                            }
                                        }
                                        div { class: "wf-row-between",
                                            span { class: "wf-status-line wf-tabular", "Line subtotal: {line_total_display}" }
                                            if price_edited {
                                                Button {
                                                    "data-testid": "{sync_test_id}",
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Sm,
                                                    onclick: move |_| {
                                                        let mut all = lines.write();
                                                        if let Some(entry) = all.get_mut(idx) {
                                                            sync_line_to_market(entry);
                                                        }
                                                        review_error.set(None);
                                                    },
                                                    "Sync to market"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else if current_stage == OrderStage::Review {
                OrderReviewCard {
                    "data-testid": "order-review-card",
                    description: "Confirm every line before placing the order. Editing returns with all raw drafts preserved.",
                    totals,
                    tax_label: "Sales tax (8.25%)",
                    test_id_prefix: "order",
                    actions: rsx! {
                        div { class: "wf-row-between",
                            Button {
                                "data-testid": "order-edit-back-btn",
                                variant: ButtonVariant::Outline,
                                onclick: move |_| {
                                    review_error.set(None);
                                    stage.set(OrderStage::Edit);
                                },
                                "Edit draft"
                            }
                            Button {
                                "data-testid": "order-submit-btn",
                                variant: ButtonVariant::Accent,
                                surface: primary_surface,
                                onclick: move |_| {
                                    let current = lines();
                                    if let Ok(place_totals) = compute_totals(&current) {
                                        let outcome = {
                                            let mut current_guard = guard.write();
                                            attempt_submit(&mut current_guard, &place_totals)
                                        };
                                        if matches!(outcome, SubmitOutcome::Accepted { .. }) {
                                            stage.set(OrderStage::Submitted);
                                        }
                                    }
                                },
                                "Place order"
                            }
                        }
                    },
                    div { class: "wf-stack", "data-testid": "order-review-lines",
                        for (idx, line) in current_lines.iter().enumerate() {
                            {
                                let line_id = line.id;
                                let line_name = line.name.clone();
                                let line_sku = line.sku.clone();
                                let unit_display = format_money_cents(line.price.committed);
                                let qty_display = line.committed_qty;
                                let line_total_display = format_money_cents(MoneyCents(line.price.committed.cents().saturating_mul(line.committed_qty)));
                                let review_line_test_id = format!("order-review-line-{idx}");
                                rsx! {
                                    div {
                                        key: "{line_id}",
                                        class: "wf-order-line",
                                        "data-testid": "{review_line_test_id}",
                                        div { class: "wf-row-between",
                                            div { class: "wf-stack",
                                                strong { "{line_name}" }
                                                span { class: "wf-status-line", "{line_sku}" }
                                            }
                                            span { class: "wf-status-line wf-tabular", "{unit_display} × {qty_display} = {line_total_display}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                div { class: "wf-stack",
                    Alert { variant: AlertVariant::Ok, "data-testid": "order-receipt",
                        AlertBody {
                            AlertTitle { "Order placed" }
                            AlertDescription { class: "wf-stack",
                                p {
                                    "Receipt: "
                                    strong { "data-testid": "order-receipt-id", "{receipt_text}" }
                                }
                                p {
                                    "Charged total: "
                                    strong { class: "wf-tabular", "{charged_total_display}" }
                                }
                                p {
                                    "Idempotency key: "
                                    code { "data-testid": "order-idempotency-key", "{idempotency_key}" }
                                }
                                p { "data-testid": "order-submit-count", "Submit count: {submit_count}" }
                            }
                        }
                    }
                    Card { class: "wf-card",
                        CardHeader {
                            CardTitle { "Duplicate submit guard" }
                            CardDescription { "Submitting again with the same idempotency key must be blocked." }
                        }
                        CardContent { class: "wf-stack",
                            div { class: "wf-row-between",
                                span { class: "wf-status-line", "Key: {idempotency_key}" }
                                Badge {
                                    "data-testid": "order-blocked-count",
                                    variant: BadgeVariant::Dashed,
                                    size: BadgeSize::Sm,
                                    "{blocked_label}"
                                }
                            }
                            Button {
                                "data-testid": "order-duplicate-submit-btn",
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                onclick: move |_| {
                                    let current = lines();
                                    if let Ok(retry_totals) = compute_totals(&current) {
                                        let mut current_guard = guard.write();
                                        let _ = attempt_submit(&mut current_guard, &retry_totals);
                                    }
                                },
                                "Attempt duplicate submit"
                            }
                            if show_duplicate_notice {
                                Alert { variant: AlertVariant::Warn, "data-testid": "order-duplicate-notice",
                                    AlertBody {
                                        AlertTitle { "Duplicate submit blocked" }
                                        AlertDescription { "The order is already committed under {idempotency_key}; the retry was rejected without a second charge." }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "wf-row-between",
                        Button {
                            "data-testid": "order-reset-btn",
                            variant: ButtonVariant::Outline,
                            onclick: move |_| {
                                let next_seq = order_seq().wrapping_add(1);
                                order_seq.set(next_seq);
                                guard.set(SubmitGuard::with_sequence("ord-3a", next_seq));
                                lines.set(initial_lines());
                                next_line_id.set(2);
                                selected_sku.set(Some(CATALOG[0].sku.to_string()));
                                tick.set(0);
                                review_error.set(None);
                                stage.set(OrderStage::Edit);
                            },
                            "New order"
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ariadyne_ui::blocks::order::parse_money_cents;

    /// Builds a single committed test line with valid draft strings.
    fn test_line(id: u32, qty: i64, price_cents: i64) -> OrderLineDraft {
        OrderLineDraft {
            id,
            sku: "sku-test".to_string(),
            name: "Test item".to_string(),
            market_cents: price_cents,
            qty_draft: qty.to_string(),
            committed_qty: qty,
            price: DraftMoneyInput::from_committed(MoneyCents(price_cents)),
            qty_error: None,
        }
    }

    #[test]
    fn parse_and_format_exact_cents() {
        assert_eq!(parse_money_cents("12"), Ok(MoneyCents(1200)));
        assert_eq!(parse_money_cents(" 12.5 "), Ok(MoneyCents(1250)));
        assert_eq!(parse_money_cents("12.05"), Ok(MoneyCents(1205)));
        assert_eq!(parse_money_cents("$8.75"), Ok(MoneyCents(875)));
        assert_eq!(
            parse_money_cents("12."),
            Err(MoneyParseError::IncompleteDecimal)
        );
        assert_eq!(
            parse_money_cents("12.345"),
            Err(MoneyParseError::TooManyDecimals)
        );
        assert_eq!(parse_money_cents("-1.00"), Err(MoneyParseError::Negative));
        assert_eq!(parse_money_cents(""), Err(MoneyParseError::Empty));
        assert_eq!(parse_money_cents("   "), Err(MoneyParseError::Empty));
        assert_eq!(
            parse_money_cents("12.3.4"),
            Err(MoneyParseError::InvalidFormat)
        );
        assert_eq!(
            parse_money_cents("abc"),
            Err(MoneyParseError::InvalidFormat)
        );
        assert_eq!(parse_money_cents("$"), Err(MoneyParseError::InvalidFormat));
        assert_eq!(
            parse_money_cents("9223372036854775807"),
            Err(MoneyParseError::Overflow)
        );
        assert_eq!(
            parse_money_cents(&format_money_cents(MoneyCents(i64::MAX))),
            Ok(MoneyCents(i64::MAX))
        );

        assert_eq!(format_money_cents(MoneyCents(1250)), "$12.50");
        assert_eq!(format_money_cents(MoneyCents(5)), "$0.05");
        assert_eq!(format_money_cents(MoneyCents(0)), "$0.00");
        assert_eq!(format_money_cents(MoneyCents(-300)), "-$3.00");
        assert_eq!(
            format_money_cents(MoneyCents(i64::MIN)),
            "-$92233720368547758.08"
        );
        assert_eq!(
            format_money_cents(MoneyCents(i64::MAX)),
            "$92233720368547758.07"
        );
    }

    #[test]
    fn quantity_parsing_enforces_range() {
        assert_eq!(parse_quantity("1"), Ok(1));
        assert_eq!(parse_quantity(" 9999 "), Ok(9999));
        assert_eq!(parse_quantity(""), Err(QuantityParseError::Empty));
        assert_eq!(parse_quantity("abc"), Err(QuantityParseError::Invalid));
        assert_eq!(parse_quantity("2.5"), Err(QuantityParseError::Invalid));
        assert_eq!(parse_quantity("-1"), Err(QuantityParseError::Invalid));
        assert_eq!(parse_quantity("0"), Err(QuantityParseError::OutOfRange));
        assert_eq!(parse_quantity("10000"), Err(QuantityParseError::OutOfRange));
        assert_eq!(
            parse_quantity("9999999999999999999999999"),
            Err(QuantityParseError::OutOfRange)
        );
    }

    #[test]
    fn compute_totals_uses_exact_half_up_integer_arithmetic() {
        assert_eq!(
            compute_totals(&[test_line(0, 3, 1250)]),
            Ok(OrderTotals {
                subtotal: MoneyCents(3750),
                tax: MoneyCents(309),
                total: MoneyCents(4059),
            })
        );
        assert_eq!(
            compute_totals(&[test_line(0, 3, 10)]),
            Ok(OrderTotals {
                subtotal: MoneyCents(30),
                tax: MoneyCents(2),
                total: MoneyCents(32),
            })
        );
        assert_eq!(
            compute_totals(&[test_line(0, 3, 1999)]),
            Ok(OrderTotals {
                subtotal: MoneyCents(5997),
                tax: MoneyCents(495),
                total: MoneyCents(6492),
            })
        );
        // 200 cents at 8.25% is exactly 16.5 cents and rounds half up to 17.
        assert_eq!(
            compute_totals(&[test_line(0, 1, 200)]),
            Ok(OrderTotals {
                subtotal: MoneyCents(200),
                tax: MoneyCents(17),
                total: MoneyCents(217),
            })
        );
        // 100 cents at 8.25% is 8.25 cents and rounds down to 8.
        assert_eq!(
            compute_totals(&[test_line(0, 1, 100)]),
            Ok(OrderTotals {
                subtotal: MoneyCents(100),
                tax: MoneyCents(8),
                total: MoneyCents(108),
            })
        );
        assert_eq!(
            compute_totals(&initial_lines()),
            Ok(OrderTotals {
                subtotal: MoneyCents(4900),
                tax: MoneyCents(404),
                total: MoneyCents(5304),
            })
        );
    }

    #[test]
    fn partial_decimal_draft_survives_market_ticks() {
        let mut lines = initial_lines();
        edit_line_price(&mut lines[0], "12.");
        assert_eq!(lines[0].price.draft, "12.");
        assert_eq!(lines[0].price.committed.cents(), 1250);
        assert_eq!(
            lines[0].price.error,
            Some(MoneyParseError::IncompleteDecimal)
        );
        assert!(lines[0].price.manually_edited);

        apply_market_price_tick(&mut lines, 1);
        assert_eq!(lines[0].price.draft, "12.");
        assert_eq!(lines[0].price.committed.cents(), 1250);
        assert_eq!(
            lines[0].price.error,
            Some(MoneyParseError::IncompleteDecimal)
        );
        assert_eq!(lines[0].market_cents, 1375);
        assert_eq!(lines[1].market_cents, 2350);
        assert_eq!(lines[1].price.draft, "$23.50");
        assert_eq!(lines[1].price.committed.cents(), 2350);
        assert_eq!(
            compute_totals(&lines),
            Ok(OrderTotals {
                subtotal: MoneyCents(4850),
                tax: MoneyCents(400),
                total: MoneyCents(5250),
            })
        );

        apply_market_price_tick(&mut lines, 2);
        assert_eq!(lines[0].price.draft, "12.");
        assert_eq!(lines[0].price.committed.cents(), 1250);
        assert_eq!(lines[0].market_cents, 1325);
        assert_eq!(lines[1].market_cents, 2425);
        assert_eq!(lines[1].price.draft, "$24.25");
        assert_eq!(
            compute_totals(&lines),
            Ok(OrderTotals {
                subtotal: MoneyCents(4925),
                tax: MoneyCents(406),
                total: MoneyCents(5331),
            })
        );

        sync_line_to_market(&mut lines[0]);
        assert!(!lines[0].price.manually_edited);
        assert_eq!(lines[0].price.draft, "$13.25");
        assert_eq!(lines[0].price.committed.cents(), 1325);
        assert_eq!(lines[0].price.error, None);
    }

    #[test]
    fn invalid_qty_draft_keeps_committed_quantity_and_text() {
        let mut line = test_line(0, 2, 1250);
        edit_line_qty(&mut line, "0");
        assert_eq!(line.qty_draft, "0");
        assert_eq!(line.committed_qty, 2);
        assert_eq!(line.qty_error, Some(QuantityParseError::OutOfRange));
        edit_line_qty(&mut line, "3");
        assert_eq!(line.qty_draft, "3");
        assert_eq!(line.committed_qty, 3);
        assert_eq!(line.qty_error, None);

        edit_line_price(&mut line, "13.5");
        assert_eq!(line.price.committed.cents(), 1350);
        assert_eq!(line.price.error, None);
        edit_line_price(&mut line, "oops");
        assert_eq!(line.price.draft, "oops");
        assert_eq!(line.price.committed.cents(), 1350);
        assert_eq!(line.price.error, Some(MoneyParseError::InvalidFormat));
    }

    #[test]
    fn submit_guard_blocks_duplicates_and_in_flight_attempts() {
        let totals = OrderTotals {
            subtotal: MoneyCents(4900),
            tax: MoneyCents(404),
            total: MoneyCents(5304),
        };
        let mut guard = SubmitGuard::with_sequence("ord-3a", 1);
        assert_eq!(guard.idempotency_key, "ord-3a-0001");

        let receipt = match attempt_submit(&mut guard, &totals) {
            SubmitOutcome::Accepted { receipt } => receipt,
            _ => panic!("expected accepted submit"),
        };
        assert_eq!(guard.submit_count, 1);
        assert_eq!(guard.committed_receipt.as_deref(), Some(receipt.as_str()));
        assert!(!guard.in_flight);
        assert_eq!(guard.blocked_duplicates, 0);

        assert_eq!(
            attempt_submit(&mut guard, &totals),
            SubmitOutcome::BlockedDuplicate {
                receipt: receipt.clone(),
            }
        );
        assert_eq!(guard.submit_count, 1);
        assert_eq!(guard.blocked_duplicates, 1);

        let mut in_flight_guard = SubmitGuard::with_sequence("ord-3a", 2);
        assert_eq!(in_flight_guard.idempotency_key, "ord-3a-0002");
        in_flight_guard.in_flight = true;
        assert_eq!(
            attempt_submit(&mut in_flight_guard, &totals),
            SubmitOutcome::BlockedInFlight
        );
        assert_eq!(in_flight_guard.submit_count, 0);
        assert_eq!(in_flight_guard.blocked_duplicates, 1);
        assert_eq!(in_flight_guard.committed_receipt, None);
    }
}
