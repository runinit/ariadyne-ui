//! Semantic markup and caller attributes for inline annotations.

use crate::common;

use ariadyne_ui::ui::{AnnotatedText, AnnotatedTextVariant};
use common::*;
use dioxus::prelude::*;

#[test]
fn emphasizes_real_inline_content_once() {
    let html = render(|| {
        rsx! {
            AnnotatedText { "Read " strong { "carefully" } }
        }
    });
    assert_has(
        &html,
        &[
            r#"<em class="v-annotated-text""#,
            r#"data-slot="annotated-text""#,
            r#"data-variant="underline""#,
            "Read ",
            "<strong>carefully</strong>",
        ],
    );
    assert_eq!(html.matches("carefully").count(), 1);
    assert_lacks(&html, &["aria-hidden", "role=", "tabindex"]);
}

#[test]
fn chooses_marks_and_forwards_overrides() {
    let html = render(|| {
        rsx! {
            AnnotatedText { variant: AnnotatedTextVariant::Circle, "First" }
            AnnotatedText {
                variant: AnnotatedTextVariant::Brackets,
                class: "note",
                id: "deadline",
                "data-slot": "custom",
                "Second"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-variant="circle""#,
            r#"data-variant="brackets""#,
            r#"class="v-annotated-text note""#,
            r#"id="deadline""#,
            r#"data-slot="custom""#,
        ],
    );
    assert_eq!(html.matches("data-slot=").count(), 2);
}
