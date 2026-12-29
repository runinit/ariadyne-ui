//! Server-rendered markup contract for `Slider`, `SliderWrapper`, `SliderRow`, and `SliderOutput`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn slider_emits_radix_single_thumb_markup_and_aria() {
    let html = render(|| {
        rsx! {
            SliderWrapper {
                SliderRow {
                    Label { "Focus duration" }
                    SliderOutput { "45 min" }
                }
                Slider {
                    value: vec![45.0],
                    range: SliderRange::new(0.0, 90.0).with_step(5.0),
                    thumb_label: SliderThumbLabel::text("Focus duration"),
                    class: "custom-slider",
                    id: "focus",
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="slider-wrapper""#,
            r#"data-slot="slider-row""#,
            r#"data-slot="slider-output""#,
            "45 min",
            r#"id="focus""#,
            r#"class="v-slider custom-slider""#,
            r#"dir="ltr""#,
            r#"data-slot="slider""#,
            r#"data-part="track""#,
            r#"data-orientation="horizontal""#,
            r#"data-appearance="organic""#,
            r#"data-motion="off""#,
            r#"aria-disabled="false""#,
            r#"data-slot="slider-track""#,
            r#"data-slot="slider-range""#,
            r#"data-slot="slider-thumb""#,
            r#"data-part="thumb""#,
            r#"data-thumb-index="0""#,
            r#"role="slider""#,
            r#"aria-label="Focus duration""#,
            r#"aria-valuemin="0""#,
            r#"aria-valuenow="45""#,
            r#"aria-valuemax="90""#,
            r#"aria-orientation="horizontal""#,
            r#"tabindex="0""#,
            r#"aria-hidden="true""#,
        ],
    );
    assert_lacks(
        &html,
        &[r#"data-disabled"#, r#"data-range"#, r#"data-pressed"#],
    );
}

#[test]
fn inverted_bounds_render_ordered_aria_limits() {
    let html =
        render(|| rsx! { Slider { range: SliderRange::new(100.0, 0.0), value: vec![45.0] } });
    assert_has(
        &html,
        &[
            r#"aria-valuemin="0""#,
            r#"aria-valuemax="100""#,
            r#"aria-valuenow="45""#,
        ],
    );
}

#[test]
fn slider_supports_multi_thumb_range_vertical_appearances_and_disabled() {
    let range = render(|| {
        rsx! {
            Slider {
                value: vec![20.0, 70.0],
                variant: SliderVariant::Pink,
                appearance: SliderAppearance::Rubber,
                form: "settings-form",
                name: "window",
                thumb_label: SliderThumbLabel::by_index(|i| {
                    if i == 0 {
                        "Interval start".to_string()
                    } else {
                        "Interval end".to_string()
                    }
                }),
            }
        }
    });
    assert_has(
        &range,
        &[
            r#"class="v-slider -pink""#,
            r#"data-range="true""#,
            r#"data-appearance="rubber""#,
            r#"data-thumb-index="0""#,
            r#"data-thumb-index="1""#,
            r#"aria-label="Interval start""#,
            r#"aria-label="Interval end""#,
            r#"aria-valuenow="20""#,
            r#"aria-valuenow="70""#,
            r#"name="window[]""#,
            r#"form="settings-form""#,
        ],
    );

    let default_multi = render(|| rsx! { Slider { default_value: vec![10.0, 50.0] } });
    assert_has(
        &default_multi,
        &[r#"aria-label="Value 1""#, r#"aria-label="Value 2""#],
    );

    let vertical = render(|| {
        rsx! {
            Slider {
                value: vec![60.0],
                orientation: SliderOrientation::Vertical,
                appearance: SliderAppearance::Line,
                disabled: true,
            }
        }
    });
    assert_has(
        &vertical,
        &[
            r#"data-orientation="vertical""#,
            r#"aria-orientation="vertical""#,
            r#"data-range="true""#,
            r#"data-appearance="line""#,
            r#"aria-disabled="true""#,
            r#"data-disabled="true""#,
            "matrix(0 1 1 0 0 0)",
        ],
    );
    assert_lacks(&vertical, &[r#"tabindex="#, r#"dir="#]);
}

#[test]
fn slider_forwards_aria_and_respects_rtl_and_inverted_edges() {
    let html = render(|| {
        rsx! {
            Slider {
                value: vec![25.0],
                dir: Direction::Rtl,
                appearance: SliderAppearance::Segmented,
                aria_labelledby: "lbl-id",
                aria_describedby: "desc-id",
                aria_invalid: "true",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"dir="rtl""#,
            r#"data-appearance="segmented""#,
            r#"aria-labelledby="lbl-id""#,
            r#"aria-describedby="desc-id""#,
            r#"aria-invalid="true""#,
            "right:0%;left:75%",
        ],
    );
}
