//! Server-rendered markup of `WarpText`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn warp_text_renders_still_readable_markup_before_browser_apis() {
    // Ported from upstream/tests/reference-typography.test.ts:
    // "all new effects render readable still content before browser APIs exist"
    let html = render(|| {
        rsx! {
            WarpText {
                text: "A 👩\u{200D}🚀 thought",
                paused: true,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="warp-text""#,
            r#"data-size="default""#,
            r#"data-running="false""#,
            r#"class="v-warp-text""#,
            r#"class="v-warp-text__words""#,
            r#"aria-hidden="true""#,
            r#"<filter id="warp-"#,
            r#"<feTurbulence"#,
            r#"type="fractalNoise""#,
            r#"<feDisplacementMap"#,
            r#"in="SourceGraphic""#,
            r#"scale="0""#,
            "A 👩\u{200D}🚀 thought",
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity", "filter:url(", "_in="]);
}

#[test]
fn warp_text_supports_sizes_non_finite_params_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            WarpText {
                id: "warp-lg",
                text: "Still legible",
                strength: f64::NAN,
                speed: f64::INFINITY,
                size: ReferenceTextSize::Lg,
                class: "custom-warp",
                style: "letter-spacing:0.02em",
                "aria-label": "Warped headline",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="warp-lg""#,
            r#"class="v-warp-text custom-warp""#,
            r#"style="letter-spacing:0.02em""#,
            r#"aria-label="Warped headline""#,
            r#"data-size="lg""#,
            r#"data-running="false""#,
            "Still legible",
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity"]);
}

#[test]
fn warp_text_sm_size_attribute() {
    let html = render(|| {
        rsx! {
            WarpText {
                text: "Compact",
                size: ReferenceTextSize::Sm,
            }
        }
    });
    assert_has(&html, &[r#"data-size="sm""#, r#"data-running="false""#]);
}
