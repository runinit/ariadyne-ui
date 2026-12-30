//! Bulk selection markup, scope announcements, and controlled header state.

use crate::common::{assert_has, assert_lacks, render};
use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn page() -> Vec<BulkSelectableItem> {
    vec![
        BulkSelectableItem::new("one"),
        BulkSelectableItem::new("two"),
        BulkSelectableItem::new("locked").with_disabled(true),
        BulkSelectableItem::new("locked"),
        BulkSelectableItem::new("  "),
    ]
}

fn actions() -> Vec<BulkAction> {
    vec![
        BulkAction::new("tag", "Tag"),
        BulkAction::destructive("delete", "Delete").with_disabled(true),
        BulkAction::new("tag", "Duplicate"),
        BulkAction::new(" ", "Blank"),
    ]
}

#[test]
fn controlled_empty_suppresses_default_and_all_children() {
    let html = render(|| {
        rsx! {
            BulkActionBar {
                visible_items: page(), actions: actions(), on_action: |_| {},
                selection: BulkSelection::empty(), default_selection: BulkSelection::items(["one"]),
                button { "Extra" }
            }
        }
    });
    assert_has(
        &html,
        &[
            "hidden",
            r#"role="region""#,
            r#"data-state="empty""#,
            r#"data-scope="items""#,
            r#"aria-label="Bulk selection actions""#,
            r#"data-slot="bulk-action-bar""#,
        ],
    );
    assert_lacks(&html, &["<button", "Extra", "selected", "role=\"status\""]);
}

#[test]
fn default_selection_skips_locks_and_first_action_wins() {
    let html = render(|| {
        rsx! {
            BulkActionBar {
                visible_items: page(), actions: actions(), on_action: |_| {}, matching_count: Some(5usize),
                default_selection: BulkSelection::items(["one", "two", "locked"]), locked_count: Some(0usize),
                id: "custom", class: "extra", aria_label: "Actions for teams", dir: Direction::Rtl,
                span { "More" }
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-bulk-bar extra",
            r#"id="custom""#,
            r#"dir="rtl""#,
            r#"aria-label="Actions for teams""#,
            r#"data-state="active""#,
            r#"role="status""#,
            r#"aria-live="polite""#,
            r#"aria-atomic="true""#,
            "2 records selected · 1 locked skipped",
            "Select all 5 matching",
            "Tag",
            "Delete",
            "More",
            "Clear selection",
        ],
    );
    assert_lacks(
        &html,
        &[
            "Bulk selection actions",
            "Duplicate",
            "Blank",
            "Visible only",
        ],
    );
    assert_eq!(html.matches(r#"data-action-id="tag""#).count(), 1);
    assert_eq!(html.matches(r#"aria-disabled="true""#).count(), 1);
    assert!(
        html.split("<button")
            .find(|s| s.contains("Delete"))
            .unwrap()
            .contains(" disabled")
    );
}

#[test]
fn matching_and_hidden_counts_are_honest_and_ids_restart_per_tree() {
    fn bars() -> Element {
        rsx! {
            DirectionProvider { dir: Direction::Rtl,
                BulkActionBar { visible_items: page(), actions: actions(), on_action: |_| {},
                    selection: BulkSelection::all_matching_excluding(["one", "locked"]), matching_count: Some(5usize),
                    locked_count: Some(2usize), disabled: true }
                BulkActionBar { visible_items: page(), actions: actions(), on_action: |_| {},
                    selection: BulkSelection::items(["other"]), item_singular: "service" }
                BulkActionBar { visible_items: page(), actions: actions(), on_action: |_| {},
                    selection: BulkSelection::all_matching(), matching_count: Some(5usize) }
            }
        }
    }
    let html = render(bars);
    assert_eq!(html, render(bars));
    assert_has(
        &html,
        &[
            "4 of 5 matching records selected (1 excluded) · 2 locked skipped",
            "All 5 matching records selected",
            "Visible only (2)",
            "1 service selected (1 outside current view)",
            r#"data-scope="all-matching""#,
            "data-disabled=true",
        ],
    );
    assert_lacks(&html, &[" dir=", "Select all 5 matching"]);
    for index in 0..3 {
        assert_eq!(
            html.matches(&format!(r#"id="bulk-action-bar-{index}-summary""#))
                .count(),
            1
        );
    }
    let first = html.split("1 service selected").next().unwrap();
    assert_eq!(first.matches("<button").count(), 4);
    assert_eq!(first.matches(r#"aria-disabled="true""#).count(), 4);
}

#[test]
fn header_keeps_checkbox_semantics_and_forwards_caller_attributes() {
    let html = render(|| {
        rsx! {
            for selected in [BulkSelection::empty(), BulkSelection::items(["one"]), BulkSelection::all_matching()] {
                BulkSelectAllCheckbox { summary: selected.summarize(&page(), None), on_toggle: |_| {} }
            }
            BulkSelectAllCheckbox { summary: BulkSelectionSummary::default(), on_toggle: |_| {},
                class: "custom", id: "empty", show_label: true, label: "Select teams" }
            BulkSelectAllCheckbox { summary: BulkSelection::empty().summarize(&page(), None), on_toggle: |_| {},
                disabled: true, aria_label: "Check rows" }
        }
    });
    assert_eq!(html.matches(r#"data-slot="checkbox""#).count(), 5);
    assert_eq!(html.matches(r#"data-bulk-select-all="true""#).count(), 5);
    assert_eq!(html.matches(r#"data-icon-only="true""#).count(), 4);
    assert_eq!(html.matches(" disabled").count(), 2);
    assert_has(
        &html,
        &[
            "v-check v-bulk-select-all custom",
            r#"role="checkbox""#,
            r#"aria-checked="false""#,
            r#"aria-checked="true""#,
            r#"aria-checked="mixed""#,
            "Select teams",
            r#"aria-label="Check rows""#,
            r#"aria-label="Select all visible""#,
            r#"id="empty""#,
        ],
    );
}
