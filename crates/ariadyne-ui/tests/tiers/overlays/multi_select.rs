//! Server-rendered markup contract for `MultiSelect`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

fn sample_options() -> Vec<MultiSelectOption> {
    vec![
        MultiSelectOption::new("writing", "Writing"),
        MultiSelectOption::new("research", "Research"),
        MultiSelectOption::new("archive", "Archive").disabled(true),
    ]
}

#[test]
fn tokens_presentation_renders_label_trigger_tokens_and_hidden_inputs() {
    let html = render(|| {
        rsx! {
            MultiSelect {
                id: "ms",
                label: "Workspaces",
                name: "workspaces",
                options: sample_options(),
                default_value: vec!["writing".into(), "archive".into(), "retired".into()],
                description: "Pick any number.",
                error: "Review choices.",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="multi-select""#,
            r#"data-presentation="tokens""#,
            r#"data-invalid="true""#,
            r#"id="ms-label""#,
            r#"for="ms""#,
            r#"id="ms""#,
            r#"data-slot="popover-trigger""#,
            r#"aria-haspopup="dialog""#,
            r#"aria-expanded="false""#,
            r#"aria-labelledby="ms-label ms-value""#,
            r#"aria-describedby="ms-description ms-error ms-status""#,
            r#"aria-invalid="true""#,
            "3 selected",
            r#"aria-label="Selected Workspaces""#,
            r#"data-slot="multi-select-remove""#,
            r#"aria-label="Remove Writing""#,
            r#"aria-label="Remove Archive""#,
            r#"aria-label="Remove retired""#,
            r#"id="ms-description""#,
            "Pick any number.",
            r#"id="ms-error""#,
            r#"role="alert""#,
            "Review choices.",
            r#"id="ms-status""#,
            r#"role="status""#,
            "3 selected.",
            r#"type="hidden""#,
            r#"name="workspaces""#,
            r#"value="writing""#,
            r#"value="archive""#,
            r#"value="retired""#,
        ],
    );
    assert_lacks(&html, &[r#"data-disabled="true""#]);
}

#[test]
fn summary_presentation_formats_selected_names_and_overflow_count() {
    let html = render(|| {
        rsx! {
            MultiSelect {
                id: "ms-sum",
                label: "Tags",
                presentation: MultiSelectPresentation::Summary,
                options: sample_options(),
                value: Some(vec![
                    "writing".into(),
                    "research".into(),
                    "retired".into(),
                ]),
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-presentation="summary""#,
            "Writing, Research +1",
            "3 selected · Edit selection",
        ],
    );
    assert_lacks(&html, &[r#"class="v-multi-select__tokens""#]);
}

#[test]
fn checklist_presentation_renders_search_options_disabled_and_unavailable_recovery() {
    let html = render(|| {
        rsx! {
            MultiSelect {
                id: "ms-check",
                label: "Workspaces",
                presentation: MultiSelectPresentation::Checklist,
                options: sample_options(),
                default_value: vec!["writing".into(), "retired".into()],
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-presentation="checklist""#,
            r#"class="v-multi-select__checklist""#,
            r#"id="ms-check""#,
            r#"type="search""#,
            r#"aria-label="Search Workspaces""#,
            r#"autocomplete="off""#,
            r#"data-slot="multi-select-options""#,
            r#"role="group""#,
            r#"aria-label="Workspaces choices""#,
            r#"id="ms-check-option-0""#,
            r#"role="checkbox""#,
            r#"aria-checked="true""#,
            r#"data-selected="true""#,
            r#"data-disabled="true""#,
            r#"for="ms-check-option-0""#,
            r#"aria-label="Unavailable selections""#,
            "No longer in this list. Kept until you remove them.",
            r#"aria-label="Remove retired""#,
            "2 selected · Search or use the arrow keys to find an option.",
        ],
    );
    assert_lacks(&html, &[r#"data-slot="popover-trigger""#]);
}

#[test]
fn empty_options_renders_empty_message() {
    let html = render(|| {
        rsx! {
            MultiSelect {
                id: "ms-empty",
                label: "Tags",
                presentation: MultiSelectPresentation::Checklist,
                options: vec![],
                empty_message: "Nothing here yet.",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-multi-select__empty""#,
            r#"role="status""#,
            "Nothing here yet.",
        ],
    );
}

#[test]
fn shares_local_corner_ownership_and_forwards_caller_overrides() {
    // Matches upstream/tests/control-appearance.test.ts.
    let html = render(|| {
        rsx! {
            MultiSelect {
                id: "ms-corner",
                label: "Tags",
                options: vec![],
                radius: ControlRadius::Soft,
                appearance: FieldAppearance::Inset,
                class: "caller-class",
                "data-testid": "custom",
            }
        }
    });
    assert_has(
        &html,
        &[
            "--v-control-radius:8px",
            r#"data-appearance="inset""#,
            "v-multi-select",
            "caller-class",
            r#"data-testid="custom""#,
        ],
    );
    assert_lacks(&html, &[r#"radius="#, r#"data-invalid="true""#]);
}

#[test]
fn disabled_control_marks_root_trigger_and_hidden_inputs() {
    let html = render(|| {
        rsx! {
            MultiSelect {
                id: "ms-dis",
                label: "Locked",
                name: "locked",
                disabled: true,
                options: sample_options(),
                default_value: vec!["writing".into()],
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-disabled="true""#,
            r#"aria-disabled="true""#,
            r#"disabled=true"#,
        ],
    );
    assert_lacks(&html, &[r#"data-invalid="true""#]);
}
