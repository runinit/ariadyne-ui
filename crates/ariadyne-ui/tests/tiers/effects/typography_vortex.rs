//! Markup tests for [`TypographyVortex`](ariadyne_ui::ui::TypographyVortex).

use crate::common;

use ariadyne_ui::ui::{ReferenceTextSize, TypographyVortex};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn ssr_still_markup_matches_upstream_contract() {
    fn app() -> Element {
        rsx! {
            TypographyVortex {
                text: "A 👩\u{200D}🚀 thought",
                paused: true,
            }
        }
    }

    let html = render(app);
    assert_has(
        &html,
        &[
            r#"data-slot="typography-vortex""#,
            r#"data-size="default""#,
            r#"data-running="false""#,
            r#"class="v-typography-vortex""#,
            r#"aria-hidden="true""#,
            r#"viewBox="0 0 640 440""#,
            r#"class="v-typography-vortex__field""#,
            r#"class="v-typography-vortex__dust""#,
            r#"class="v-typography-vortex__label""#,
            "A 👩\u{200D}🚀 thought",
            "data-vortex-ring=\"\"",
            r#"lengthAdjust="spacingAndGlyphs""#,
            r#"opacity="0""#,
            r#"r="0""#,
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity", "data-state="]);
    assert_eq!(html.matches("data-vortex-ring=\"\"").count(), 7);
    assert_eq!(html.matches("<circle").count(), 23); // 1 mask lens + 22 dust dots
}

#[test]
fn sizes_clamping_and_caller_overrides_merge() {
    fn app() -> Element {
        rsx! {
            TypographyVortex {
                id: "custom-vortex",
                class: "my-vortex",
                style: "color:red",
                "aria-label": "Orbiting phrase",
                text: "Orbit",
                rings: 100.0,
                speed: f64::NAN,
                size: ReferenceTextSize::Lg,
            }
        }
    }

    let html = render(app);
    assert_has(
        &html,
        &[
            r#"id="custom-vortex""#,
            r#"class="v-typography-vortex my-vortex""#,
            r#"style="color:red""#,
            r#"aria-label="Orbiting phrase""#,
            r#"data-size="lg""#,
            r#"data-running="false""#,
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity"]);
    assert_eq!(html.matches("data-vortex-ring=\"\"").count(), 10);
}

#[test]
fn mask_and_text_path_references_resolve_to_defs() {
    fn app() -> Element {
        rsx! {
            TypographyVortex {
                text: "Ideas",
                rings: 2.0,
                size: ReferenceTextSize::Sm,
            }
        }
    }

    let html = render(app);
    assert_has(
        &html,
        &["data-size=\"sm\"", "mask=\"url(#vortex-", "href=\"#vortex-"],
    );
    assert_eq!(html.matches("data-vortex-ring=\"\"").count(), 3);
}
