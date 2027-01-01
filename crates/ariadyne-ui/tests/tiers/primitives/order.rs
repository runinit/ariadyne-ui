//! Server-rendered markup and helper tests for the `order` workflow block.

use crate::common::{assert_has, render};
use ariadyne_ui::blocks::order::{
    DraftMoneyInput, MoneyCents, MoneyParseError, OrderLayoutShell, OrderReviewCard, OrderTotals,
    OrderTotalsCard, QuantityParseError, SubmitGuard, SubmitOutcome, compute_bps_tax,
    compute_order_totals, format_money_cents, parse_money_cents, parse_quantity_in_range,
};
use dioxus::prelude::*;

#[test]
fn order_layout_totals_and_review_cards_render_exact_amounts() {
    let html = render(|| {
        let totals = OrderTotals {
            subtotal: MoneyCents::from_cents(2_500),
            tax: MoneyCents::from_cents(206),
            total: MoneyCents::from_cents(2_706),
        };
        rsx! {
            OrderLayoutShell {
                toolbar: rsx! { div { "Quote toolbar" } },
                summary: rsx! {
                    OrderTotalsCard {
                        totals,
                        title: "Summary",
                        description: "Live minor-unit totals",
                        test_id_prefix: "ord",
                        footer: rsx! { button { "Continue" } },
                    }
                },
                OrderReviewCard {
                    totals,
                    title: "Confirm order",
                    description: "Review every line",
                    test_id_prefix: "rev",
                    actions: rsx! { button { "Place order" } },
                    div { "2x Widget" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-block-order-grid",
            "Quote toolbar",
            "Summary",
            "Live minor-unit totals",
            r#"data-testid="ord-subtotal""#,
            r#"data-testid="ord-tax""#,
            r#"data-testid="ord-total""#,
            "v-block-totals-row--grand",
            "$25.00",
            "$2.06",
            "$27.06",
            "Continue",
            "Confirm order",
            "Review every line",
            r#"data-testid="rev-subtotal""#,
            r#"data-testid="rev-tax""#,
            r#"data-testid="rev-total""#,
            "2x Widget",
            "Place order",
        ],
    );
}

#[test]
fn money_tax_quantity_and_draft_helpers_preserve_exactness() {
    assert_eq!(parse_money_cents("$12.50"), Ok(MoneyCents(1_250)));
    assert_eq!(format_money_cents(MoneyCents(1_250)), "$12.50");
    assert_eq!(
        parse_money_cents("12."),
        Err(MoneyParseError::IncompleteDecimal)
    );
    assert_eq!(parse_quantity_in_range("3", 1, 5), Ok(3));
    assert_eq!(
        parse_quantity_in_range("9", 1, 5),
        Err(QuantityParseError::OutOfRange)
    );
    assert_eq!(compute_bps_tax(MoneyCents(2_500), 825), Ok(MoneyCents(206)));
    assert_eq!(
        compute_order_totals([(2, MoneyCents(1_000)), (1, MoneyCents(500))], 825),
        Ok(OrderTotals {
            subtotal: MoneyCents(2_500),
            tax: MoneyCents(206),
            total: MoneyCents(2_706),
        })
    );

    let mut draft = DraftMoneyInput::from_committed(MoneyCents(1_000));
    draft.edit("14.");
    draft.apply_external_quote(MoneyCents(1_200));
    assert_eq!(draft.draft, "14.");
    assert_eq!(draft.committed, MoneyCents(1_000));
    assert!(!draft.is_valid());
    draft.sync_to(MoneyCents(1_200));
    assert_eq!(draft.draft, "$12.00");
    assert!(draft.is_valid());
}

#[test]
fn submit_guard_blocks_in_flight_and_duplicate_commits() {
    let mut guard = SubmitGuard::with_sequence("order", 7);
    assert_eq!(guard.idempotency_key(), "order-0007");

    let first = guard.begin();
    let Ok(attempt) = first else {
        panic!("expected first begin to succeed");
    };
    assert_eq!(guard.begin(), Err(SubmitOutcome::BlockedInFlight));
    assert_eq!(
        guard.commit(attempt, "rcpt-0007"),
        SubmitOutcome::Accepted {
            receipt: "rcpt-0007".to_string(),
        }
    );
    assert_eq!(
        guard.attempt_commit("rcpt-other"),
        SubmitOutcome::BlockedDuplicate {
            receipt: "rcpt-0007".to_string(),
        }
    );
    assert_eq!(guard.submit_count(), 1);
    assert_eq!(guard.blocked_duplicates(), 2);
}
