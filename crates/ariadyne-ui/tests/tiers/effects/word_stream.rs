//! Server-rendered markup of `WordStream`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn word_stream_renders_still_accessible_markup_before_browser_apis() {
    // Ported from upstream/tests/reference-typography.test.ts:
    // "all new effects render readable still content before browser APIs exist"
    let html = render(|| {
        rsx! {
            WordStream {
                text: "A 👩\u{200D}🚀 thought",
                paused: true,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="word-stream""#,
            r#"data-size="default""#,
            r#"data-running="false""#,
            r#"class="v-word-stream""#,
            r#"class="v-word-stream__words""#,
            "A 👩\u{200D}🚀 thought",
            r#"aria-hidden="true""#,
            r#"class="v-word-stream__visual""#,
            r#"data-stream-phrase="""#,
            r#"data-stream-word="""#,
        ],
    );
    assert_lacks(&html, &["NaN", r#"data-ready="true""#]);
}

#[test]
fn word_stream_joins_pipe_separated_phrases_and_supports_sizes_and_overrides() {
    let html = render(|| {
        rsx! {
            WordStream {
                id: "stream-lg",
                text: "First phrase | Second phrase",
                word_gap: f64::NAN,
                hold: f64::INFINITY,
                drift: -50.0,
                size: ReferenceTextSize::Lg,
                class: "custom-stream",
                style: "letter-spacing:0.01em",
                "aria-label": "Streaming headline",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="stream-lg""#,
            r#"class="v-word-stream custom-stream""#,
            r#"style="letter-spacing:0.01em""#,
            r#"aria-label="Streaming headline""#,
            r#"data-size="lg""#,
            r#"data-running="false""#,
            "First phrase. Second phrase",
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity"]);
}

#[test]
fn word_stream_sm_size_attribute() {
    let html = render(|| {
        rsx! {
            WordStream {
                text: "Short | Line",
                size: ReferenceTextSize::Sm,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-size="sm""#,
            r#"data-running="false""#,
            "Short. Line",
        ],
    );
}
