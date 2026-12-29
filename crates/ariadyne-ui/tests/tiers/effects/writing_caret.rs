//! Server-rendered contract for the decorative writing mark.

use crate::common;

use ariadyne_ui::ui::WritingCaret;
use common::*;
use dioxus::prelude::*;

#[test]
fn active_mark_is_decorative_and_still_before_mount() {
    let html = render(|| rsx! { WritingCaret { active: true } });
    assert_has(
        &html,
        &[
            "<span",
            r#"class="v-writing-caret""#,
            r#"data-slot="writing-caret""#,
            r#"aria-hidden="true""#,
            "pointer-events:none",
            "opacity:var(--writing-caret-resolved-opacity, var(--writing-caret-opacity, 1))",
        ],
    );
    assert_lacks(
        &html,
        &["role=", "tabindex=", "data-animating", "data-quiet"],
    );
}

#[test]
fn caller_styles_and_attributes_survive() {
    let html = render(|| {
        rsx! {
            WritingCaret { id: "mark", class: "accent", "data-label": "end", style: "color:red; opacity: .4" }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="mark""#,
            "v-writing-caret",
            "accent",
            r#"data-label="end""#,
            "color:red",
            "opacity: .4",
            "pointer-events:none",
        ],
    );
    assert_lacks(&html, &["--writing-caret-resolved-opacity"]);
}

#[test]
fn explicit_opacity_is_bounded_and_wins_over_inline_opacity() {
    let html = render(|| {
        rsx! {
            WritingCaret { opacity: -0.5, style: "opacity:.7" }
            WritingCaret { opacity: f64::NAN }
        }
    });
    assert_has(
        &html,
        &[
            "opacity:.7;opacity:0;pointer-events:none",
            "opacity:1;pointer-events:none",
        ],
    );
    assert_lacks(&html, &["NaN", "--writing-caret-resolved-opacity"]);
}
