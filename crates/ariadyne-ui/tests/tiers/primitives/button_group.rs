//! Server-rendered markup of `ButtonGroup` and `ButtonGroupUtility`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn button_group_renders_role_selection_and_attributes() {
    let html = render(|| {
        rsx! {
            ButtonGroup {
                default_value: Some("week".to_string()),
                "aria-label": "Schedule range",
                ButtonGroupItem { value: "day", "Day" }
                ButtonGroupItem { value: "week", "Week" }
                ButtonGroupItem { value: "month", disabled: true, "Month" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-seg""#,
            r#"data-slot="button-group""#,
            r#"data-part="root""#,
            r#"data-togglegroup="""#,
            r#"role="group""#,
            r#"aria-label="Schedule range""#,
            r#"data-slot="button-group-item""#,
            r#"data-part="item""#,
            r#"aria-pressed="false""#,
            r#"data-state="off""#,
            r#"aria-pressed="true""#,
            r#"data-state="on""#,
            " disabled",
        ],
    );
    assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 1);
    assert_eq!(html.matches(r#"data-state="on""#).count(), 1);
    assert_eq!(html.matches(r#"aria-pressed="false""#).count(), 2);
    assert_eq!(html.matches(r#"data-state="off""#).count(), 2);
}

#[test]
fn button_group_controlled_value_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            ButtonGroup {
                value: Some("month".to_string()),
                default_value: Some("day".to_string()),
                class: "-pink custom-group",
                "data-slot": "range-group",
                ButtonGroupItem {
                    value: "day",
                    class: "mine",
                    "data-slot": "range-item",
                    "data-part": "choice",
                    "Day"
                }
                ButtonGroupItem { value: "month", "Month" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-seg -pink custom-group""#,
            r#"data-slot="range-group""#,
            r#"class="v-btn -ghost -sm mine""#,
            r#"data-slot="range-item""#,
            r#"data-part="choice""#,
        ],
    );
    assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 1);
    assert_eq!(html.matches(r#"aria-pressed="false""#).count(), 1);
}

#[test]
fn controlled_empty_selection_overrides_default() {
    let html = render(|| {
        let mut value = use_signal(|| None::<String>);
        rsx! {
            ButtonGroup {
                value,
                default_value: "week",
                on_value_change: move |next: Option<String>| value.set(next),
                ButtonGroupItem { value: "week", "Week" }
            }
        }
    });
    assert_has(&html, &[r#"aria-pressed="false""#, r#"data-state="off""#]);
}

#[test]
fn button_group_utility_handles_shapes_and_items() {
    let html = render(|| {
        rsx! {
            div {
                ButtonGroupUtility {
                    "aria-label": "Quick actions",
                    ButtonGroupUtilityItem { "aria-label": "Search", "S" }
                    ButtonGroupUtilityItem { variant: IconButtonVariant::Ink, "aria-label": "Add", "A" }
                }
                ButtonGroupUtility {
                    shapes: true,
                    class: "shaped-group",
                    "aria-label": "Shaped actions",
                    ButtonGroupUtilityItem { "aria-label": "Share", "H" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-utility""#,
            r#"data-slot="button-group-utility""#,
            r#"data-slot="button-group-utility-item""#,
            r#"class="v-ibtn""#,
            r#"class="v-ibtn -ink""#,
            r#"type="button""#,
            r#"aria-label="Quick actions""#,
            r#"aria-label="Search""#,
            r#"aria-label="Add""#,
            r#"data-shapes="""#,
            r#"class="v-utility shaped-group""#,
        ],
    );
    assert_eq!(html.matches("data-shapes").count(), 1);
    assert_lacks(&html, &[r#"data-shapes="false""#, r#"data-shapes="true""#]);
}

#[test]
fn button_group_item_outside_group_renders_unpressed() {
    let html = render(|| {
        rsx! {
            ButtonGroupItem { value: "solo", "Solo" }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="button-group-item""#,
            r#"aria-pressed="false""#,
            r#"data-state="off""#,
            "Solo</button>",
        ],
    );
}
