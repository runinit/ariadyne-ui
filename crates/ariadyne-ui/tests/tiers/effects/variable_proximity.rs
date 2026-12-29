//! Server-rendered markup contract and upstream typography tests for [`VariableProximity`].

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_readable_still_markup_before_browser_apis_exist() {
    let html = render(|| {
        rsx! {
            VariableProximity {
                text: "A 👩\u{200D}🚀 thought",
                paused: true,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="variable-proximity""#,
            r#"data-variant="weight""#,
            r#"data-size="default""#,
            r#"data-running="false""#,
            r#"class="v-variable-proximity""#,
            r#"class="v-variable-proximity__accessible""#,
            r#"aria-hidden="true""#,
            r#"class="v-variable-proximity__line""#,
            r#"class="v-variable-proximity__word""#,
            r#"data-proximity-letter="""#,
            "A 👩\u{200D}🚀 thought",
            r#"font-variation-settings:&#34;wght&#34; 350, &#34;wdth&#34; 100"#,
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity"]);
    assert_eq!(
        html.matches("data-proximity-letter=").count(),
        9,
        "expected A + rocket-astronaut ZWJ grapheme + 7 letters of thought: {html}"
    );
}

#[test]
fn pressure_extreme_axes_produce_finite_still_output() {
    let html = render(|| {
        rsx! {
            VariableProximity {
                text: "wide",
                variant: VariableProximityVariant::Pressure,
                from_weight: -999.0,
                to_weight: f64::INFINITY,
                radius: f64::NAN,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-variant="pressure""#,
            r#"&#34;wght&#34; 200, &#34;wdth&#34; 75"#,
        ],
    );
    assert_lacks(&html, &["Infinity", "NaN"]);
}

#[test]
fn forwards_size_and_merges_caller_attributes() {
    let html = render(|| {
        rsx! {
            VariableProximity {
                id: "custom-vp",
                text: "Room to grow",
                size: ReferenceTextSize::Lg,
                class: "extra-proximity",
                style: "max-width:480px",
                aria_label: "Interactive headline",
                "data-slot": "override-slot",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="custom-vp""#,
            r#"data-size="lg""#,
            r#"data-slot="override-slot""#,
            r#"class="v-variable-proximity extra-proximity""#,
            r#"style="max-width:480px""#,
            r#"aria-label="Interactive headline""#,
        ],
    );
}
