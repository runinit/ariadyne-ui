//! Server-rendered markup of `Field` and its parts.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

fn collect_ids(html: &str) -> Vec<&str> {
    let mut ids = Vec::new();
    let mut rest = html;
    while let Some(pos) = rest.find(" id=\"") {
        let after = &rest[pos + 5..];
        if let Some(end) = after.find('"') {
            ids.push(&after[..end]);
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    ids
}

/// Port of upstream `tests/field-accessibility.test.ts`:
/// "a field can show help and an error without duplicate document IDs".
#[test]
fn help_and_error_have_unique_ids_and_invalid_wire() {
    let html = render(|| {
        rsx! {
            Field { invalid: true, control_id: "project",
                FieldLabel { "Project" }
                FieldControl {
                    r#as: |slot: Slot| rsx! { input { ..slot.attributes } },
                }
                FieldDescription { "Use the project name." }
                FieldError { "This name is already in use." }
            }
        }
    });
    let ids = collect_ids(&html);
    let unique: std::collections::HashSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len(), "duplicate IDs in {html}");
    assert_has(
        &html,
        &[
            r#"data-slot="field""#,
            r#"data-part="root""#,
            r#"data-state="error""#,
            r#"class="v-field -invalid""#,
            r#"for="project""#,
            r#"id="project""#,
            r#"data-part="input""#,
            r#"aria-invalid="true""#,
            r#"data-slot="field-description""#,
            r#"data-part="message""#,
            r#"role="alert""#,
        ],
    );
}

/// Port of upstream `tests/field-accessibility.test.ts`:
/// "a field with no description does not point at a nonexistent message".
#[test]
fn field_without_description_omits_aria_describedby() {
    let html = render(|| {
        rsx! {
            Field { control_id: "name",
                FieldControl {
                    r#as: |slot: Slot| rsx! { input { ..slot.attributes } },
                }
            }
        }
    });
    assert_has(
        &html,
        &[r#"data-state="rest""#, r#"class="v-field""#, r#"id="name""#],
    );
    assert_lacks(&html, &["aria-describedby=", "aria-invalid="]);
}

#[test]
fn supports_appearances_layouts_radius_and_error_dedup() {
    let html = render(|| {
        rsx! {
            Field {
                variant: FieldVariant::Invalid,
                appearance: FieldAppearance::Contour,
                layout: FieldLayout::Inline,
                radius: ControlRadius::Soft,
                class: "extra",
                FieldLabel { "Owner" }
                FieldControl {
                    r#as: |slot: Slot| rsx! { input { r#type: "text", ..slot.attributes } },
                }
                FieldError {
                    errors: vec![
                        String::new(),
                        "Required.".into(),
                        "Too short.".into(),
                        "Required.".into(),
                    ],
                }
            }
            Field {
                appearance: FieldAppearance::Editorial,
                layout: FieldLayout::Integrated,
                FieldLabel { "Note" }
            }
            Field { appearance: FieldAppearance::Inset,
                FieldLabel { "Tag" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-field -invalid extra""#,
            r#"data-state="error""#,
            r#"data-appearance="contour""#,
            r#"data-layout="inline""#,
            "--v-control-radius:8px",
            "Required. Too short.",
            r#"data-appearance="editorial""#,
            r#"data-layout="integrated""#,
            r#"data-appearance="inset""#,
        ],
    );
}

#[test]
fn fieldset_legend_fieldgroup_and_overrides() {
    let html = render(|| {
        rsx! {
            FieldSet { class: "fs-extra",
                FieldLegend { class: "lg-extra", "Account" }
                FieldGroup { class: "fg-extra",
                    Field { control_id: "email",
                        FieldLabel { class: "lbl-extra", "Email" }
                        FieldControl {
                            aria_required: "true",
                            r#as: |slot: Slot| rsx! { input { r#type: "email", ..slot.attributes } },
                        }
                        FieldDescription { id: "email-help", "Work address." }
                    }
                }
                FieldGroup {
                    r#as: |slot: Slot| rsx! { section { class: "custom-group", ..slot.attributes, {slot.children} } },
                    Field { control_id: "handle",
                        FieldLabel { "Handle" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<fieldset"#,
            r#"data-flow-fields="""#,
            r#"data-slot="field-set""#,
            r#"class="fs-extra""#,
            r#"<legend"#,
            r#"data-slot="field-legend""#,
            r#"class="v-label lg-extra""#,
            r#"data-slot="field-group""#,
            r#"class="fg-extra""#,
            r#"class="v-label lbl-extra""#,
            r#"aria-required="true""#,
            r#"id="email-help""#,
            r#"<section"#,
            r#"class="custom-group""#,
        ],
    );
}
