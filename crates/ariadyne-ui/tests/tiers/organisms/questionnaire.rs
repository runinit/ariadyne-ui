//! Server-rendered markup of `Questionnaire` and its parts.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

#[test]
fn renders_all_parts_roles_and_radio_attributes() {
    let html = render(|| {
        rsx! {
            Questionnaire {
                presentation: QuestionnairePresentation::Stacked,
                radius: ControlRadius::Soft,
                class: "q-extra",
                QuestionnaireProgress { value: 1.0, total: 3.0, label: "Brief progress" }
                QuestionnaireQuestion {
                    legend { "Working rhythm" }
                    QuestionnaireLabel { r#for: "rhythm-note", "Optional detail" }
                    QuestionnaireOptions {
                        name: Some("rhythm".to_string()),
                        default_value: Some("daily".to_string()),
                        aria_label: "Working rhythm",
                        selector_shape: SelectorShape::Pebble,
                        selector_tone: SelectorTone::Blue,
                        selector_size: SelectorSize::Sm,
                        selector_indicator: SelectorIndicator::Diamond,
                        QuestionnaireOption {
                            value: "daily",
                            input_attributes: attributes!(input { required: true }),
                            QuestionnaireOptionBody {
                                b { "Daily" }
                                small { "Short check-in" }
                            }
                        }
                        QuestionnaireOption {
                            value: "locked",
                            disabled: true,
                            selector_shape: SelectorShape::Flower,
                            selector_tone: SelectorTone::Olive,
                            show_selector_indicator: false,
                            QuestionnaireOptionBody { "Locked" }
                        }
                        QuestionnaireOption {
                            value: "weekly",
                            QuestionnaireOptionBody { "Weekly" }
                        }
                    }
                }
                QuestionnaireWeekdays { class: "wd-extra",
                    QuestionnaireWeekday { class: "d-extra",
                        input { r#type: "checkbox", name: "days", value: "M" }
                        "M"
                    }
                    QuestionnaireWeekday {
                        input { r#type: "checkbox", name: "days", value: "T", checked: true }
                        "T"
                    }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="questionnaire""#,
            r#"data-part="root""#,
            r#"data-presentation="stacked""#,
            "--v-control-radius:8px",
            r#"class="v-quest q-extra""#,
            r#"data-slot="questionnaire-progress""#,
            r#"class="v-quest__progress""#,
            "1 of 3",
            r#"aria-label="Brief progress""#,
            r#"role="progressbar""#,
            r#"data-slot="questionnaire-question""#,
            r#"class="v-quest__q""#,
            r#"data-slot="questionnaire-label""#,
            r#"for="rhythm-note""#,
            r#"data-slot="questionnaire-options""#,
            r#"class="v-quest__opts""#,
            r#"role="radiogroup""#,
            r#"aria-label="Working rhythm""#,
            r#"data-slot="questionnaire-option""#,
            r#"data-selector-shape="pebble""#,
            r#"data-selector-shape="flower""#,
            r#"data-selector-indicator="diamond""#,
            r#"data-selector-indicator="none""#,
            r#"data-stable-hit="""#,
            r#"data-state="checked""#,
            r#"data-state="unchecked""#,
            r#"data-slot="questionnaire-option-input""#,
            r#"type="radio""#,
            r#"name="rhythm""#,
            r#"value="daily""#,
            r#"value="locked""#,
            r#"value="weekly""#,
            r#"checked=true"#,
            r#"disabled=true"#,
            r#"required=true"#,
            r#"data-slot="questionnaire-selector""#,
            r#"data-slot="questionnaire-option-body""#,
            r#"class="v-quest__opt-body""#,
            r#"data-slot="questionnaire-weekdays""#,
            r#"class="v-weekdays wd-extra""#,
            r#"data-slot="questionnaire-weekday""#,
            r#"class="d-extra""#,
        ],
    );
}

#[test]
fn controlled_empty_selection_overrides_the_default_radio() {
    let html = render(|| {
        rsx! {
            QuestionnaireOptions {
                value: None::<String>,
                default_value: Some("daily".to_string()),
                on_value_change: |_: Option<String>| {},
                QuestionnaireOption { value: "daily", "Daily" }
            }
        }
    });

    assert_has(&html, &[r#"type="radio""#, r#"data-state="unchecked""#]);
    assert_lacks(&html, &[r#"data-state="checked""#, "checked=true"]);
}

#[test]
fn supports_presentations_and_custom_progress_children() {
    let html = render(|| {
        rsx! {
            Questionnaire {
                QuestionnaireProgress { value: 2.0, total: 2.0,
                    span { "All done" }
                }
            }
            Questionnaire { presentation: QuestionnairePresentation::Journey,
                QuestionnaireQuestion { legend { "Step" } }
            }
            Questionnaire { presentation: QuestionnairePresentation::Worksheet,
                QuestionnaireQuestion { legend { "Sheet" } }
            }
        }
    });

    assert_has(
        &html,
        &[
            "All done",
            r#"data-presentation="journey""#,
            r#"data-presentation="worksheet""#,
        ],
    );
    assert_lacks(&html, &[r#"role="progressbar""#]);
}

#[test]
fn progress_defaults_label_and_clamps_values() {
    let html = render(|| {
        rsx! {
            QuestionnaireProgress { value: 10.0, total: 4.0 }
        }
    });
    assert_has(
        &html,
        &[
            "4 of 4",
            r#"aria-label="Questions answered""#,
            r#"aria-valuenow="100""#,
        ],
    );
}

#[test]
fn caller_overrides_and_disabled_input_attributes_propagate() {
    let html = render(|| {
        rsx! {
            QuestionnaireOptions {
                class: "opts-extra",
                id: "custom-group",
                QuestionnaireOption {
                    value: "a",
                    class: "opt-extra",
                    style: "min-height:48px",
                    input_attributes: attributes!(input { disabled: true, aria_describedby: "help" }),
                    QuestionnaireOptionBody { class: "body-extra", "Option A" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"class="v-quest__opts opts-extra""#,
            r#"id="custom-group""#,
            r#"class="v-quest__opt opt-extra""#,
            "min-height:48px",
            r#"aria-describedby="help""#,
            r#"aria-disabled="true""#,
            r#"class="v-quest__opt-body body-extra""#,
        ],
    );
}
