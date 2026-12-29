//! Server-rendered markup of `AnimatedNumber`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

/// Ported from `upstream/tests/number-motion.test.ts`.
#[test]
fn ssr_exposes_final_formatted_value_without_client_motion_tracks() {
    let html = render(|| {
        rsx! {
            AnimatedNumber {
                value: -1250.5,
                from: 0.0,
                treatment: AnimatedNumberTreatment::Roll,
                locale: "de-DE",
                format: NumberFormatOptions {
                    minimum_fraction_digits: Some(2),
                    ..Default::default()
                },
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="animated-number""#,
            r#"data-treatment="roll""#,
            r#"data-quiet=true"#,
            r#"class="v-animated-number""#,
            r#"class="v-animated-number__accessible""#,
            r#"class="v-animated-number__visual""#,
            r#"aria-hidden="true""#,
            "-1.250,50",
        ],
    );
    assert!(
        !html.contains("__track"),
        "SSR must not render rolling tracks: {html}"
    );
}

#[test]
fn non_finite_values_render_fallback_and_forward_caller_attributes() {
    let html = render(|| {
        rsx! {
            AnimatedNumber {
                value: f64::NAN,
                fallback: "N/A",
                class: "custom-metric",
                id: "missing-total",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="missing-total""#,
            "v-animated-number custom-metric",
            "N/A",
        ],
    );
}
