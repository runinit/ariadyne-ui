//! Markup contract tests for [`ariadyne_ui::ui::Swapy`].

use crate::common;

use ariadyne_ui::ui::{Swapy, SwapyItem, SwapyVariant};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn sample_items() -> Vec<SwapyItem> {
    vec![
        SwapyItem {
            id: "a".into(),
            label: "First".into(),
            content: rsx! { "One" },
        },
        SwapyItem {
            id: "b".into(),
            label: "Second".into(),
            content: rsx! { "Two" },
        },
        SwapyItem {
            id: "c".into(),
            label: "Third".into(),
            content: rsx! { "Three" },
        },
    ]
}

fn extract_swap_ids(html: &str) -> Vec<&str> {
    let mut ids = Vec::new();
    let needle = "data-swap-id=\"";
    let mut rest = html;
    while let Some(idx) = rest.find(needle) {
        let after = &rest[idx + needle.len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        ids.push(&after[..end]);
        rest = &after[end + 1..];
    }
    ids
}

/// Ported from `upstream/tests/reference-layouts.test.ts`.
#[test]
fn swappable_cards_render_caller_order_and_real_keyboard_alternatives() {
    let html = render(|| {
        rsx! {
            Swapy {
                items: sample_items(),
                order: vec!["c".to_string(), "a".to_string(), "b".to_string()],
            }
        }
    });
    assert_eq!(extract_swap_ids(&html), vec!["c", "a", "b"]);
    assert_has(
        &html,
        &[
            "data-slot=\"swapy\"",
            "data-variant=\"grid\"",
            "data-disabled=\"false\"",
            "data-dragged=\"false\"",
            "data-drop-target=\"false\"",
            "aria-label=\"Move Third\"",
            "aria-label=\"Move First earlier\"",
            "aria-label=\"Move First later\"",
            "aria-describedby=\"cojeev-swapy-instructions-",
            "role=\"status\"",
            "3 cards ready to arrange.",
        ],
    );
    assert_lacks(&html, &["No cards to arrange."]);
}

#[test]
fn empty_and_single_card_states_render_accurate_status_and_disabled_controls() {
    let empty = render(|| {
        rsx! {
            Swapy { items: Vec::new() }
        }
    });
    assert_has(
        &empty,
        &["No cards to arrange.", "0 cards ready to arrange."],
    );

    let single = render(|| {
        rsx! {
            Swapy {
                items: vec![SwapyItem {
                    id: "only".into(),
                    label: "Solo".into(),
                    content: rsx! { "Alone" },
                }],
            }
        }
    });
    assert_has(
        &single,
        &["1 card ready to arrange.", "aria-label=\"Move Solo\""],
    );
}

#[test]
fn list_variant_disabled_state_and_caller_overrides_merge() {
    let html = render(|| {
        let disabled = use_signal(|| true);
        rsx! {
            Swapy {
                id: "my-swapy",
                class: "extra-class",
                style: "max-width:480px",
                "data-testid": "board",
                items: sample_items(),
                variant: SwapyVariant::List,
                disabled,
            }
        }
    });
    assert_has(
        &html,
        &[
            "id=\"my-swapy\"",
            "class=\"v-swapy extra-class\"",
            "style=\"max-width:480px\"",
            "data-testid=\"board\"",
            "data-variant=\"list\"",
            "data-disabled=\"true\"",
        ],
    );
}

#[test]
fn controlled_empty_order_uses_item_order_instead_of_the_default() {
    let html = render(|| {
        rsx! {
            Swapy {
                items: sample_items(),
                order: Vec::<String>::new(),
                default_order: vec!["c".to_string()],
            }
        }
    });
    assert_eq!(extract_swap_ids(&html), vec!["a", "b", "c"]);
}

#[test]
fn default_order_reconciles_duplicates_and_missing_ids() {
    let html = render(|| {
        rsx! {
            Swapy {
                items: sample_items(),
                default_order: vec![
                    "c".to_string(),
                    "ghost".to_string(),
                    "c".to_string(),
                ],
            }
        }
    });
    assert_eq!(extract_swap_ids(&html), vec!["c", "a", "b"]);
}
