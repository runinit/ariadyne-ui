//! Server-rendered semantics and bounds of `Meter`.

use crate::common;

use ariadyne_ui::ui::Meter;
use common::{assert_has, render};
use dioxus::prelude::*;

#[test]
fn measurement_has_a_name_value_text_and_caller_attributes() {
    let html = render(|| {
        rsx! {
            Meter { label: "Storage", value: 7.5, max: 10.0,
                value_text: "7.5 of 10 GB", id: "storage", class: "custom" }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="meter""#,
            r#"aria-label="Storage""#,
            r#"aria-valuetext="7.5 of 10 GB""#,
            r#"value="7.5""#,
            r#"min="0""#,
            r#"max="10""#,
            r#"id="storage""#,
            r#"class="v-meter__control custom""#,
            "7.5 of 10 GB",
        ],
    );
}

#[test]
fn bounds_and_non_finite_values_render_valid_measurements() {
    let html = render(|| {
        rsx! {
            Meter { label: "Invalid", value: f64::NAN, min: 5.0, max: 3.0 }
            Meter { label: "Clamped", value: 14.0, min: 2.0, max: 10.0 }
            Meter { label: "Below", value: -12.0, min: -5.0, max: 5.0 }
            Meter { label: "Infinite", value: f64::INFINITY, min: 3.0, max: 12.0 }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-valuetext="0 / 100""#,
            r#"value="0""#,
            r#"aria-valuetext="10 / 10""#,
            r#"value="10""#,
            r#"aria-valuetext="-5 / 5""#,
            r#"aria-valuetext="3 / 12""#,
        ],
    );
}
