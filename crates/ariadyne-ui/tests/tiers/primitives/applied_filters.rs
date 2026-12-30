//! Server markup and removal affordances for controlled applied filters.

use crate::common;

use ariadyne_ui::ui::{AppliedFilter, AppliedFilters};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn filters() -> Vec<AppliedFilter> {
    vec![
        AppliedFilter::new("region", "Europe"),
        AppliedFilter {
            disabled: true,
            ..AppliedFilter::new("policy", "Required")
        },
        AppliedFilter::new("region", "Duplicate"),
        AppliedFilter::new("  ", "Missing key"),
    ]
}

#[test]
fn unique_filter_actions_have_names_and_respect_locks() {
    let html = render(|| {
        rsx! {
            AppliedFilters {
                label: "Applied filters",
                items: filters(),
                return_focus_id: "search",
                on_remove: |_| {},
                on_clear: |_| {},
            }
        }
    });
    assert_has(
        &html,
        &[
            "<ul",
            r#"role="list""#,
            r#"data-slot="applied-filters""#,
            r#"aria-label="Applied filters""#,
            r#"data-part="remove""#,
            r#"data-filter-id="region""#,
            r#"aria-label="Remove Europe""#,
            r#"data-filter-id="policy""#,
            r#"aria-label="Remove Required""#,
            r#"aria-hidden="true""#,
        ],
    );
    assert_eq!(html.matches("<li").count(), 2);
    assert_eq!(html.matches(r#"type="button""#).count(), 2);
    let (first, second) = html.split_once("</li>").unwrap();
    assert_lacks(first, &[" disabled", "aria-disabled"]);
    assert_has(second, &[" disabled", r#"aria-disabled="true""#]);
    assert_lacks(
        &html,
        &[
            "Duplicate",
            "Missing key",
            "clear-all",
            "aria-selected",
            "aria-pressed",
        ],
    );
}

#[test]
fn disabled_group_blocks_every_action_and_forwards_attributes() {
    let html = render(|| {
        rsx! {
            AppliedFilters {
                id: "regions",
                label: "Default name",
                aria_label: "Regions",
                items: vec![AppliedFilter::new("eu", "Europe"), AppliedFilter::new("asia", "Asia")],
                return_focus_id: "search",
                disabled: true,
                on_remove: |_| {},
                on_clear: |_| {},
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="regions""#,
            r#"aria-label="Regions""#,
            r#"data-part="clear-all""#,
            "Clear all",
        ],
    );
    assert_lacks(&html, &["Default name"]);
    assert_eq!(html.matches("<li").count(), 3);
    assert_eq!(html.matches(r#"aria-disabled="true""#).count(), 3);
}

#[test]
fn clear_requires_a_callback() {
    let html = render(|| {
        rsx! {
            AppliedFilters {
                label: "Regions",
                items: vec![AppliedFilter::new("eu", "Europe"), AppliedFilter::new("asia", "Asia")],
                return_focus_id: "search",
                on_remove: |_| {},
            }
        }
    });
    assert_eq!(html.matches("<button").count(), 2);
    assert_lacks(&html, &["clear-all"]);
}

#[test]
fn empty_group_is_hidden() {
    let html = render(|| {
        rsx! {
            AppliedFilters {
                label: "Regions",
                items: Vec::<AppliedFilter>::new(),
                return_focus_id: "search",
                on_remove: |_| {},
                on_clear: |_| {},
            }
        }
    });
    assert_has(&html, &["<ul", " hidden"]);
    assert_lacks(&html, &["<li", "<button"]);
}
