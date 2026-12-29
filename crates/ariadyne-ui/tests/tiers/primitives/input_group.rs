//! Server-rendered markup contract for `InputGroup`, `InputGroupAddon`, `InputGroupButton`,
//! `InputGroupInput`, `InputGroupText`, `InputGroupTextarea`, `InputSearch`, `InputSearchDisk`,
//! and `InputSearchScope`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn input_group_owns_corners_without_leaking_onto_input_group_input() {
    let html = render(|| {
        rsx! {
            InputGroup {
                appearance: FieldAppearance::Inset,
                radius: ControlRadius::Soft,
                InputGroupInput {
                    name: "slug",
                    default_value: "personal-space",
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="input-group""#,
            r#"data-part="root""#,
            r#"data-stable-hit="""#,
            r#"data-appearance="inset""#,
            "--v-control-radius:8px",
            r#"class="v-igroup""#,
            r#"data-slot="input-group-input""#,
            r#"data-part="input""#,
            r#"name="slug""#,
            r#"value="personal-space""#,
        ],
    );
    assert_lacks(
        &html,
        &[r#" appearance=""#, r#" radius=""#, r#"data-motion="off""#],
    );
    let input_tag = html
        .split("<input")
        .nth(1)
        .and_then(|rest| rest.split('>').next())
        .unwrap_or_default();
    assert!(
        !input_tag.contains("--v-control-radius"),
        "expected corner token to stay on InputGroup, got <input{input_tag}>"
    );
}

#[test]
fn input_group_editorial_disables_motion_and_renders_all_group_parts() {
    let html = render(|| {
        rsx! {
            InputGroup {
                id: "addr",
                appearance: FieldAppearance::Editorial,
                radius: ControlRadius::Square,
                class: "custom-group",
                style: "max-width:420px",
                InputGroupAddon {
                    class: "custom-addon",
                    InputGroupText {
                        class: "custom-text",
                        "notes /"
                    }
                }
                InputGroupInput {
                    id: "addr-input",
                    value: Some("draft".to_string()),
                    placeholder: "slug",
                }
                InputGroupButton {
                    id: "addr-save",
                    variant: ButtonVariant::Accent,
                    class: "custom-btn",
                    "Save"
                }
            }
            InputGroup {
                id: "composer",
                InputGroupTextarea {
                    id: "composer-area",
                    appearance: FieldAppearance::Contour,
                    radius: ControlRadius::Round,
                    name: "body",
                    rows: 3,
                    value: Some("Hello".to_string()),
                }
                InputGroupButton {
                    id: "composer-send",
                    disabled: true,
                    "Send"
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"id="addr""#,
            r#"class="v-igroup custom-group""#,
            r#"data-appearance="editorial""#,
            r#"data-motion="off""#,
            "--v-control-radius:0px",
            "max-width:420px",
            r#"data-slot="input-group-addon""#,
            r#"data-part="addon""#,
            r#"class="v-addon custom-addon""#,
            r#"data-slot="input-group-text""#,
            r#"class="custom-text""#,
            "notes /",
            r#"data-slot="input-group-input""#,
            r#"id="addr-input""#,
            r#"value="draft""#,
            r#"placeholder="slug""#,
            r#"data-slot="input-group-button""#,
            r#"id="addr-save""#,
            r#"class="v-btn -accent custom-btn""#,
            "Save",
            r#"data-slot="input-group-textarea""#,
            r#"id="composer-area""#,
            r#"data-appearance="contour""#,
            "--v-control-radius:20px",
            r#"name="body""#,
            r#"rows=3"#,
            "Hello",
            r#"id="composer-send""#,
            "disabled",
        ],
    );
}

#[test]
fn input_search_renders_disk_and_scope_with_caller_overrides() {
    let html = render(|| {
        rsx! {
            InputSearch {
                id: "search-bar",
                class: "custom-search",
                InputSearchDisk {
                    id: "search-disk",
                    class: "custom-disk",
                    Icon { icon: icons::SEARCH }
                }
                InputWrapper {
                    InputControl {
                        id: "search-field",
                        placeholder: "Search notes",
                    }
                }
                InputSearchScope {
                    id: "search-scope",
                    class: "custom-scope",
                    Badge { "All" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="input-search""#,
            r#"id="search-bar""#,
            r#"class="v-search custom-search""#,
            r#"data-slot="input-search-disk""#,
            r#"data-part="icon""#,
            r#"id="search-disk""#,
            r#"class="v-search__disk custom-disk""#,
            r#"data-icon-name="search""#,
            r#"data-slot="input-search-scope""#,
            r#"id="search-scope""#,
            r#"class="v-scope custom-scope""#,
            r#"data-slot="badge""#,
            "All",
        ],
    );
}
