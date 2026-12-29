//! Server-rendered markup of `CaretSwap`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn caret_swap_renders_still_accessible_markup_before_browser_apis() {
    // Ported from upstream/tests/reference-typography.test.ts:
    // "all new effects render readable still content before browser APIs exist"
    let html = render(|| {
        rsx! {
            CaretSwap {
                from_text: "Before",
                to_text: "A 👩\u{200D}🚀 thought",
                paused: true,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="caret-swap""#,
            r#"data-size="default""#,
            r#"data-running="false""#,
            r#"data-state="complete""#,
            r#"class="v-caret-swap""#,
            r#"class="v-caret-swap__accessible""#,
            "A 👩\u{200D}🚀 thought",
            r#"aria-hidden="true""#,
            r#"class="v-caret-swap__frame""#,
            r#"class="v-caret-swap__measure""#,
            r#"class="v-caret-swap__text""#,
            r#"class="v-caret-swap__caret""#,
        ],
    );
    assert_lacks(&html, &["NaN", r#"class="v-caret-swap__block""#]);
}

#[test]
fn caret_swap_supports_sizes_non_finite_duration_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            CaretSwap {
                id: "swap-lg",
                from_text: "Old note",
                to_text: "Fresh idea",
                duration: f64::NAN,
                size: ReferenceTextSize::Lg,
                class: "custom-swap",
                style: "letter-spacing:0.01em",
                "aria-label": "Headline transition",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="swap-lg""#,
            r#"class="v-caret-swap custom-swap""#,
            r#"style="letter-spacing:0.01em""#,
            r#"aria-label="Headline transition""#,
            r#"data-size="lg""#,
            r#"data-running="false""#,
            r#"data-state="complete""#,
            "Old note",
            "Fresh idea",
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity"]);
}

#[test]
fn caret_swap_sm_size_attribute() {
    let html = render(|| {
        rsx! {
            CaretSwap {
                from_text: "One",
                to_text: "Two",
                size: ReferenceTextSize::Sm,
            }
        }
    });
    assert_has(&html, &[r#"data-size="sm""#, r#"data-running="false""#]);
}
