//! Unit and SSR smoke tests for the documentation site.

use crate::{
    inventory::{ComponentStatus, all_entries, done_count, total_count},
    search::search_catalog,
};

#[test]
fn inventory_counts_match_phase_2() {
    assert_eq!(total_count(), 172);
    assert_eq!(done_count(), 42);
    assert_eq!(
        all_entries()
            .iter()
            .filter(|entry| entry.status == ComponentStatus::Done)
            .count(),
        42
    );
}

#[test]
fn search_ranks_exact_matches_first() {
    let hits = search_catalog("button");
    assert!(!hits.is_empty());
    assert_eq!(hits[0].entry.name, "button");

    let empty = search_catalog("");
    assert!(!empty.is_empty());

    let none = search_catalog("zzzz-no-such-component");
    assert!(none.is_empty());
}
