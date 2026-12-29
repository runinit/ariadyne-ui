//! Server-rendered markup contract for `FallingText`.

use crate::common;

use ariadyne_ui::ui::{FallingText, ReferenceTextSize};
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_readable_still_markup_on_server_matching_upstream_test() {
    let html = render(|| {
        rsx! {
            FallingText { text: "A 👩\u{200D}🚀 thought", paused: true }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="falling-text""#,
            r#"data-size="default""#,
            r#"data-running="false""#,
            r#"data-state="still""#,
            r#"class="v-falling-text""#,
            r#"class="v-falling-text__accessible""#,
            "A 👩\u{200D}🚀 thought",
            r#"class="v-falling-text__sentence""#,
            r#"aria-hidden="true""#,
            r#"data-falling-word="""#,
        ],
    );
    assert!(!html.contains("NaN"), "markup must stay finite: {html}");
}

#[test]
fn emits_size_variants_and_word_spans() {
    let sm = render(|| {
        rsx! {
            FallingText { text: "Small stage words", size: ReferenceTextSize::Sm }
        }
    });
    let lg = render(|| {
        rsx! {
            FallingText { text: "Large stage", size: ReferenceTextSize::Lg }
        }
    });
    assert_has(
        &sm,
        &[
            r#"data-size="sm""#,
            r#"<span data-falling-word="">Small</span>"#,
            r#"<span data-falling-word="">stage</span>"#,
            r#"<span data-falling-word="">words</span>"#,
        ],
    );
    assert_has(&lg, &[r#"data-size="lg""#]);
}

#[test]
fn merges_caller_attributes_classes_styles_and_aria() {
    let html = render(|| {
        rsx! {
            FallingText {
                text: "Caller overrides",
                id: "falling-root",
                class: "extra-stage",
                style: "max-width:480px",
                "aria-label": "Falling words stage",
                role: "region",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="falling-root""#,
            r#"class="v-falling-text extra-stage""#,
            r#"style="max-width:480px""#,
            r#"aria-label="Falling words stage""#,
            r#"role="region""#,
        ],
    );
}
