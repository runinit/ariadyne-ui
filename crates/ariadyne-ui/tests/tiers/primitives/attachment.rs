//! Server-rendered markup of `Attachment`, `AttachmentType`, `AttachmentName`,
//! `AttachmentMeta`, `AttachmentActions`, and `AttachmentAction`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_all_six_exports_with_upstream_tags_classes_slots_and_parts() {
    let html = render(|| {
        rsx! {
            Attachment {
                AttachmentType { "TXT" }
                AttachmentName {
                    "weekly-notes.txt"
                    AttachmentMeta { "Local example · plain text" }
                }
                AttachmentActions {
                    AttachmentAction { aria_label: "Download weekly notes",
                        Icon { icon: icons::DOWNLOAD }
                    }
                    AttachmentAction { aria_label: "Remove attachment",
                        Icon { icon: icons::X }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div class="v-attach""#,
            r#"data-slot="attachment""#,
            r#"data-part="root""#,
            r#"<span class="v-disk""#,
            r#"data-slot="attachment-type""#,
            "TXT</span>",
            r#"<span class="v-attach__name""#,
            r#"data-slot="attachment-name""#,
            r#"data-part="title""#,
            "weekly-notes.txt",
            r#"<span class="v-attach__meta""#,
            r#"data-slot="attachment-meta""#,
            r#"data-part="description""#,
            "Local example · plain text</span>",
            r#"<span class="v-actions""#,
            r#"data-slot="attachment-actions""#,
            r#"data-part="footer""#,
            r#"<button "#,
            r#"class="v-ibtn""#,
            r#"type="button""#,
            r#"data-slot="attachment-action""#,
            r#"aria-label="Download weekly notes""#,
            r#"aria-label="Remove attachment""#,
            r#"data-icon-name="download""#,
            r#"data-icon-name="x""#,
        ],
    );
    assert_lacks(
        &html,
        &[r#"data-slot="disk""#, r#"data-slot="icon-button""#],
    );
}

#[test]
fn supports_wrapped_name_and_meta_container() {
    let html = render(|| {
        rsx! {
            Attachment {
                AttachmentType { "PDF" }
                div {
                    AttachmentName { "report.pdf" }
                    AttachmentMeta { "2.4 MB" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div class="v-attach""#,
            r#"<div><span class="v-attach__name""#,
            "report.pdf</span>",
            r#"<span class="v-attach__meta""#,
            "2.4 MB</span></div>",
        ],
    );
}

#[test]
fn forwards_caller_attributes_styles_disabled_and_overrides() {
    let html = render(|| {
        rsx! {
            Attachment {
                id: "row-1",
                class: "extra-row",
                style: "max-width:420px",
                "data-slot": "custom-attachment",
                AttachmentType {
                    class: "extra-type",
                    title: "Text document",
                    "MD"
                }
                AttachmentName {
                    class: "extra-name",
                    title: "notes.md",
                    "notes.md"
                    AttachmentMeta {
                        class: "extra-meta",
                        "4 KB"
                    }
                }
                AttachmentActions {
                    class: "extra-actions",
                    AttachmentAction {
                        id: "act-1",
                        class: "extra-action",
                        aria_label: "Remove notes",
                        disabled: true,
                        r#type: "submit",
                        "data-slot": "custom-action",
                        style: "opacity:0.6",
                        Icon { icon: icons::TRASH_2 }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-attach extra-row""#,
            r#"id="row-1""#,
            r#"style="max-width:420px""#,
            r#"data-slot="custom-attachment""#,
            r#"data-part="root""#,
            r#"class="v-disk extra-type""#,
            r#"title="Text document""#,
            r#"class="v-attach__name extra-name""#,
            r#"title="notes.md""#,
            r#"class="v-attach__meta extra-meta""#,
            r#"class="v-actions extra-actions""#,
            r#"class="v-ibtn extra-action""#,
            r#"id="act-1""#,
            r#"aria-label="Remove notes""#,
            "disabled=true",
            r#"type="submit""#,
            r#"data-slot="custom-action""#,
            r#"style="opacity:0.6""#,
        ],
    );
}
