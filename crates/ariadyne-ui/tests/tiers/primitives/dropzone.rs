//! Server-rendered markup contract for `Dropzone`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn default_markup_exposes_roles_aria_and_structure() {
    let html = render(|| rsx! { Dropzone {} });
    assert_has(
        &html,
        &[
            r#"data-slot="dropzone""#,
            r#"data-part="root""#,
            r#"data-drop=""#,
            r#"data-state="rest""#,
            r#"role="button""#,
            r#"tabindex="0""#,
            r#"aria-describedby=""#,
            r#"class="v-drop""#,
            r#"type="file""#,
            r#"hidden=true"#,
            r#"style="display:none""#,
            r#"data-slot="dropzone-art""#,
            r#"data-shape="pebble-soft""#,
            r#"data-shape="daisy-12""#,
            r#"data-slot="dropzone-symbol""#,
            r#"data-icon-name="upload""#,
            r#"data-slot="dropzone-copy""#,
            "A place for your files",
            "Drop files here, or choose from your device.",
            r#"data-slot="dropzone-action""#,
            "Choose files",
            r#"data-icon-name="arrow-up-right""#,
            r#"data-slot="dropzone-help""#,
            "Any file type.",
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"aria-disabled="#,
            r#"data-slot="dropzone-receipt""#,
            r#"data-slot="dropzone-error""#,
        ],
    );
    assert_has(&html, &[r#"multiple=true"#]);
}

#[test]
fn compact_variant_and_constraints_render_expected_attributes_and_help() {
    let html = render(|| {
        rsx! {
            Dropzone {
                variant: DropzoneVariant::Compact,
                accept: "image/*, .pdf",
                max_size: 5 * 1024 * 1024,
                multiple: false,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-drop -compact""#,
            r#"accept="image/*, .pdf""#,
            "Accepts image/*, .pdf. Up to 5.0 MB per file. One file at a time.",
        ],
    );
    assert_lacks(&html, &[r#"multiple=true"#]);
}

#[test]
fn disabled_sets_state_tabindex_aria_and_input_disabled() {
    let html = render(|| rsx! { Dropzone { disabled: true } });
    assert_has(
        &html,
        &[
            r#"data-state="disabled""#,
            r#"tabindex="-1""#,
            r#"aria-disabled="true""#,
            r#"disabled="true""#,
        ],
    );
}

#[test]
fn caller_overrides_and_describedby_merge_cleanly() {
    let html = render(|| {
        rsx! {
            Dropzone {
                id: "my-dz",
                class: "extra-dz",
                aria_label: "Upload receipts",
                aria_describedby: "external-note",
                style: "max-width:420px",
                div { "data-custom": "true", "Custom copy" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="my-dz""#,
            r#"class="v-drop extra-dz""#,
            r#"aria-label="Upload receipts""#,
            r#"style="max-width:420px""#,
            r#"data-custom="true""#,
            "Custom copy",
            "external-note",
            "-help external-note",
        ],
    );
    assert_lacks(&html, &[r#"data-slot="dropzone-art""#]);
}
