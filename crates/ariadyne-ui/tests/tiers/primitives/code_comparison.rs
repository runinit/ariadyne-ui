//! Server-rendered contracts for unified code comparisons.
use crate::common;

use ariadyne_ui::ui::CodeComparison;
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn named_region_has_line_headers_and_a_stable_filter() {
    let html = render(|| {
        rsx! {
            CodeComparison { label: "Example", before: "same\nold\n", after: "same\nnew\nextra\n" }
        }
    });
    assert_has(
        &html,
        &[
            "data-slot=\"code-comparison\"",
            "role=\"region\"",
            "aria-label=\"Example\"",
            "2 added · 1 removed",
            "aria-pressed=\"false\"",
            "Changes only",
            "scope=\"col\"",
            "data-change=\"unchanged\"",
            "data-change=\"removed\"",
            "data-change=\"added\"",
            ">−<",
            ">+<",
            "<td>3</td>",
        ],
    );
    assert_lacks(&html, &["aria-disabled=\"true\""]);
}

#[test]
fn caller_overrides_and_untrusted_source_remain_text() {
    let html = render(|| {
        rsx! {
            CodeComparison { label: "Original", before: "", after: "\t<script>  &\n",
                class: "custom", aria_label: "Custom title", id: "diff" }
        }
    });
    assert_has(
        &html,
        &[
            "v-code-comparison",
            "custom",
            "aria-label=\"Custom title\"",
            "id=\"diff\"",
            "aria-disabled=\"true\"",
            "<code>\t",
            "script",
            "  &",
        ],
    );
    assert_lacks(&html, &["<script>", "aria-label=\"Original\""]);
}

#[test]
fn empty_and_equal_sources_never_offer_a_useless_filter() {
    let empty = render(|| rsx! { CodeComparison { label: "Empty", before: "", after: "" } });
    let equal =
        render(|| rsx! { CodeComparison { label: "Same", before: "a\n\n", after: "a\n\n" } });
    for html in [&empty, &equal] {
        assert_has(
            html,
            &[
                "No changes",
                "aria-disabled=\"true\"",
                "aria-pressed=\"false\"",
            ],
        );
        assert_lacks(html, &["data-change=\"added\"", "data-change=\"removed\""]);
    }
    assert_lacks(&empty, &["<table"]);
    assert_eq!(equal.matches("data-change=\"unchanged\"").count(), 2);
}

#[test]
fn otherwise_identical_lines_explain_changed_terminators() {
    let html = render(|| {
        rsx! {
            CodeComparison { label: "Line endings", before: "one\r\ntwo", after: "one\ntwo\n" }
        }
    });
    assert_has(&html, &["2 added · 2 removed", "CRLF", "No final newline"]);
    assert_eq!(html.matches("<code>one</code>").count(), 2);
    assert_eq!(html.matches("<code>two</code>").count(), 2);
}
