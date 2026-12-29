//! Server-rendered markup contract for `NumberInput`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

/// Ported from `upstream/tests/number-motion.test.ts`.
#[test]
fn ssr_exposes_real_spinbutton_input_and_two_disabled_step_buttons() {
    let html = render(|| {
        rsx! {
            NumberInput {
                value: Some(0.2),
                aria_label: "Quantity",
                disabled: true,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="number-input""#,
            r#"data-presentation="stepper""#,
            r#"data-focused="false""#,
            r#"data-disabled="true""#,
            r#"data-readonly="false""#,
            r#"data-invalid="false""#,
            r#"role="spinbutton""#,
            r#"type="text""#,
            r#"inputmode="decimal""#,
            r#"value="0.2""#,
            r#"aria-valuenow="0.2""#,
            r#"aria-label="Quantity""#,
            r#"aria-label="Decrease value""#,
            r#"aria-label="Increase value""#,
            r#"data-icon-name="minus""#,
            r#"data-icon-name="plus""#,
        ],
    );
    assert_eq!(
        html.matches(" disabled=true").count(),
        // decrease button + input + increase button
        3,
        "expected disabled on input and both step buttons: {html}"
    );
    assert_lacks(&html, &["data-scrubbing", "v-number-input__scrub"]);
}

#[test]
fn quantity_and_scrub_presentations_render_bounds_labels_and_ticks() {
    let html = render(|| {
        rsx! {
            NumberInput {
                id: "qty",
                name: "qty",
                presentation: NumberInputPresentation::Quantity,
                appearance: FieldAppearance::Inset,
                radius: ControlRadius::Round,
                default_value: 10.0,
                min: 0.0,
                max: 10.0,
                step: 2.0,
                decrement_label: "Remove item",
                increment_label: "Add item",
                class: "extra-outer",
                style: "max-width:260px",
                aria_describedby: "qty-help",
            }
            NumberInput {
                id: "scrub",
                presentation: NumberInputPresentation::Scrub,
                appearance: FieldAppearance::Contour,
                value: Some(24.5),
                min: 0.0,
                max: 500.0,
                step: 0.5,
                locale: "de-DE",
                format: NumberFormatOptions {
                    minimum_fraction_digits: Some(2),
                    ..Default::default()
                },
                scrub_label: "Slide to adjust",
                aria_describedby: "scrub-help",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-number-input extra-outer""#,
            "--v-control-radius:20px",
            "max-width:260px",
            r#"data-presentation="quantity""#,
            r#"data-appearance="inset""#,
            r#"id="qty""#,
            r#"name="qty""#,
            r#"aria-valuenow="10""#,
            r#"aria-valuemin="0""#,
            r#"aria-valuemax="10""#,
            r#"aria-label="Remove item""#,
            r#"aria-label="Add item""#,
            r#"aria-describedby="qty-help""#,
            r#"data-presentation="scrub""#,
            r#"data-appearance="contour""#,
            r#"class="v-btn -ghost v-number-input__scrub""#,
            r#"aria-label="Slide to adjust""#,
            r#"aria-describedby="scrub-help""#,
            r#"class="v-number-input__ruler""#,
            r#"class="v-number-input__grip""#,
            "Drag to adjust",
            r#"data-icon-name="arrow-left""#,
            r#"data-icon-name="arrow-right""#,
            "24,50",
        ],
    );
    assert_eq!(html.matches("<i></i>").count(), 17, "{html}");
}

#[test]
fn readonly_invalid_empty_and_overrides_follow_contract() {
    let html = render(|| {
        rsx! {
            NumberInput {
                id: "ro",
                value: Some(8.0),
                readonly: true,
                aria_label: "Read only",
            }
            NumberInput {
                id: "inv",
                default_value: 3.0,
                aria_invalid: "true",
                aria_label: "Invalid",
                placeholder: "None",
            }
            NumberInput {
                id: "empty",
                value: None::<f64>,
                default_value: 42.0,
                placeholder: "—",
                aria_label: "Empty",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="ro""#,
            r#"data-readonly="true""#,
            r#"readonly"#,
            r#"id="inv""#,
            r#"data-invalid="true""#,
            r#"aria-invalid="true""#,
        ],
    );
    assert_lacks(&html, &["data-scrubbing"]);
    let empty = html
        .split('<')
        .find(|tag| tag.starts_with("input ") && tag.contains(r#"id="empty""#))
        .expect("empty numeric input");
    assert_has(empty, &[r#"placeholder="—""#, r#"value="""#]);
    assert_lacks(empty, &["aria-valuenow"]);
}
