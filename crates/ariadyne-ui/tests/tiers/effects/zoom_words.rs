//! Server-rendered markup of `ZoomWords`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn zoom_words_renders_still_accessible_markup_before_browser_apis() {
    // Ported from upstream/tests/reference-typography.test.ts:
    // "all new effects render readable still content before browser APIs exist"
    let html = render(|| {
        rsx! {
            ZoomWords {
                text: "A 👩\u{200D}🚀 thought",
                paused: true,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="zoom-words""#,
            r#"data-size="default""#,
            r#"data-running="false""#,
            r#"class="v-zoom-words""#,
            r#"class="v-zoom-words__words""#,
            "A 👩\u{200D}🚀 thought",
            r#"aria-hidden="true""#,
            r#"class="v-zoom-words__camera""#,
            r#"class="v-zoom-words__track""#,
        ],
    );
    assert_lacks(&html, &["NaN", r#"data-ready="true""#]);
}

#[test]
fn zoom_words_supports_sizes_non_finite_params_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            ZoomWords {
                id: "zoom-lg",
                text: "Words come into focus",
                word_gap: f64::NAN,
                zoom: f64::INFINITY,
                size: ReferenceTextSize::Lg,
                class: "custom-zoom",
                style: "letter-spacing:0.01em",
                "aria-label": "Zooming headline",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="zoom-lg""#,
            r#"class="v-zoom-words custom-zoom""#,
            r#"style="letter-spacing:0.01em""#,
            r#"aria-label="Zooming headline""#,
            r#"data-size="lg""#,
            r#"data-running="false""#,
            "Words come into focus",
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity"]);
}

#[test]
fn zoom_words_sm_size_attribute() {
    let html = render(|| {
        rsx! {
            ZoomWords {
                text: "One two three",
                size: ReferenceTextSize::Sm,
            }
        }
    });
    assert_has(&html, &[r#"data-size="sm""#, r#"data-running="false""#]);
}
