//! Server-rendered search highlights and literal matching.

use crate::common;

use ariadyne_ui::ui::{SearchHighlight, matches_search};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn highlights_repeated_matches_and_preserves_attributes() {
    let html = render(|| {
        rsx! {
            SearchHighlight {
                text: "Ops & ops [1]",
                query: "OPS",
                id: "matches",
                class: "custom",
                "data-slot": "custom-highlight",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-search-highlight custom""#,
            r#"id="matches""#,
            r#"data-slot="custom-highlight""#,
            "<mark>Ops</mark>",
            "<mark>ops</mark>",
            "&#38;",
            "[1]",
        ],
    );
}

#[test]
fn empty_query_and_literal_input_render_as_text() {
    let html = render(|| {
        rsx! {
            SearchHighlight { text: "<script>.*</script>", query: "" }
        }
    });
    assert_has(&html, &["&#60;script&#62;.*&#60;/script&#62;"]);
    assert_lacks(&html, &["<mark", "<script>"]);
    assert!(matches_search("BÉTA beta [x]", "beta [X]"));
    assert!(!matches_search("BÉTA", "béta"));
}

#[test]
fn literal_matches_use_utf8_boundaries_and_never_overlap() {
    let html = render(|| {
        rsx! {
            SearchHighlight { text: "📄 ééé.", query: "éé" }
            SearchHighlight { text: "<Ops>", query: "<ops>" }
        }
    });
    assert_has(
        &html,
        &["📄 <mark>éé</mark>é.", "<mark>&#60;Ops&#62;</mark>"],
    );
    assert_lacks(&html, &["<Ops>"]);
}
