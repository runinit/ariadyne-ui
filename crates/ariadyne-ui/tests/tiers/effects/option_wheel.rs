//! Server-rendered markup of `OptionWheel`.

use crate::common;

use ariadyne_ui::ui::{OptionWheel, OptionWheelItem, OptionWheelPresentation, OptionWheelSide};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn sample_items() -> Vec<OptionWheelItem> {
    vec![
        OptionWheelItem {
            id: "a".to_string(),
            label: "First".to_string(),
            description: Some("First study".to_string()),
        },
        OptionWheelItem {
            id: "b".to_string(),
            label: "Second".to_string(),
            description: Some("Second study".to_string()),
        },
    ]
}

#[test]
fn ssr_has_single_selected_option_with_invalid_controlled_index() {
    fn app() -> Element {
        rsx! {
            OptionWheel { items: sample_items(), selected_index: Some(99) }
        }
    }
    let html = render(app);
    assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1);
    assert_has(
        &html,
        &[
            r#"role="listbox""#,
            r#"data-slot="option-wheel""#,
            r#"data-selected-index="1""#,
        ],
    );
}

#[test]
fn empty_selector_renders_empty_state_without_fake_selection() {
    fn app() -> Element {
        rsx! {
            OptionWheel { items: Vec::<OptionWheelItem>::new() }
        }
    }
    let html = render(app);
    assert_has(
        &html,
        &[
            "No options available.",
            "No selection",
            r#"data-selected-index="-1""#,
            r#"tabindex="-1""#,
        ],
    );
    assert_lacks(
        &html,
        &[r#"aria-selected="true""#, "aria-activedescendant="],
    );
}

#[test]
fn caller_overrides_and_variants_are_preserved() {
    fn app() -> Element {
        rsx! {
            OptionWheel {
                id: "my-wheel",
                class: "custom-wheel",
                aria_label: "Pick direction",
                side: OptionWheelSide::Right,
                presentation: OptionWheelPresentation::Compact,
                items: sample_items(),
                default_index: 1,
            }
        }
    }
    let html = render(app);
    assert_has(
        &html,
        &[
            r#"id="my-wheel""#,
            "v-option-wheel custom-wheel",
            r#"aria-label="Pick direction""#,
            r#"data-side="right""#,
            r#"data-presentation="compact""#,
            r#"data-selected-index="1""#,
            r#"role="status""#,
            "Second study",
            r#"data-morph="fill""#,
        ],
    );
    assert_eq!(html.matches(r#"role="option""#).count(), 1);
}
