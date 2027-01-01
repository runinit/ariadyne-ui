//! Server-rendered markup contract for `AlertDialog` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn closed_trigger_exposes_dialog_aria_and_omits_content() {
    let html = render(|| {
        rsx! {
            AlertDialog {
                AlertDialogTrigger { id: "open", "Archive note" }
                AlertDialogContent {
                    AlertDialogHeader {
                        AlertDialogTitle { "Archive this note?" }
                    }
                    AlertDialogDescription { "You can restore it later." }
                    AlertDialogFooter {
                        AlertDialogCancel { "Keep note" }
                        AlertDialogAction { "Archive" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"type="button""#,
            r#"aria-haspopup="dialog""#,
            r#"aria-expanded="false""#,
            r#"data-state="closed""#,
            r#"data-slot="alert-dialog-trigger""#,
            r#"data-part="trigger""#,
            r#"data-dialog-open="""#,
            r#"id="open""#,
        ],
    );
    assert_lacks(
        &html,
        &[
            "aria-controls=",
            r#"role="alertdialog""#,
            "Archive this note?",
            "You can restore it later.",
        ],
    );
}

#[test]
fn open_alert_dialog_renders_overlay_content_aria_links_and_buttons() {
    let html = render(|| {
        rsx! {
            AlertDialog { default_open: true,
                AlertDialogTrigger { "Archive note" }
                AlertDialogPortal {
                    AlertDialogContent {
                        AlertDialogHeader {
                            AlertDialogTitle { "Archive this note?" }
                        }
                        AlertDialogDescription { "The note moves to archive." }
                        AlertDialogFooter {
                            AlertDialogCancel { "Keep note" }
                            AlertDialogAction { "Archive note" }
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-expanded="true""#,
            "aria-controls=",
            r#"data-state="open""#,
            r#"data-slot="alert-dialog-overlay""#,
            r#"data-part="overlay""#,
            "v-scrim",
            r#"popover="manual""#,
            r#"style="pointer-events: auto""#,
            r#"role="alertdialog""#,
            r#"aria-modal="true""#,
            "aria-labelledby=",
            "aria-describedby=",
            r#"tabindex="-1""#,
            r#"data-slot="alert-dialog-content""#,
            r#"data-part="content""#,
            "v-dialog",
            r#"data-slot="alert-dialog-header""#,
            r#"data-part="header""#,
            "v-dialog__head",
            r#"data-slot="alert-dialog-title""#,
            r#"data-part="title""#,
            "v-section",
            r#"data-slot="alert-dialog-description""#,
            r#"data-part="description""#,
            "v-body-2",
            r#"data-slot="alert-dialog-footer""#,
            r#"data-part="footer""#,
            "v-dialog__actions",
            r#"data-slot="alert-dialog-cancel""#,
            "v-btn -secondary",
            r#"data-slot="alert-dialog-action""#,
            "v-btn -danger",
            r#"data-part="action""#,
        ],
    );

    // Ensure overlay renders before content so top-layer stacking places content above scrim.
    let (Some(overlay_idx), Some(content_idx)) = (
        html.find(r#"data-slot="alert-dialog-overlay""#),
        html.find(r#"data-slot="alert-dialog-content""#),
    ) else {
        panic!("expected both overlay and content in rendered HTML");
    };
    assert!(overlay_idx < content_idx);

    // Ensure aria-labelledby and aria-describedby match the rendered title and description IDs.
    let title_id = extract_attr(&html, r#"data-slot="alert-dialog-title""#, "id");
    let desc_id = extract_attr(&html, r#"data-slot="alert-dialog-description""#, "id");
    assert_has(
        &html,
        &[
            &format!(r#"aria-labelledby="{title_id}""#),
            &format!(r#"aria-describedby="{desc_id}""#),
        ],
    );
}

#[test]
fn show_close_button_renders_cancel_button_with_aria_label() {
    let html = render(|| {
        rsx! {
            AlertDialog { open: true,
                AlertDialogTrigger { "Open" }
                AlertDialogContent { show_close_button: true,
                    AlertDialogHeader {
                        AlertDialogTitle { "Confirm" }
                    }
                    AlertDialogDescription { "Proceed carefully." }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="alert-dialog-cancel""#,
            r#"aria-label="Close""#,
            "absolute right-4 top-4",
            "×",
        ],
    );
}

#[test]
fn as_child_forwarding_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            AlertDialog { open: true,
                AlertDialogTrigger {
                    r#as: |slot: Slot| rsx! { a { href: "#archive", ..slot.attributes, {slot.children} } },
                    "Archive"
                }
                AlertDialogContent {
                    id: "custom-dialog",
                    class: "custom-content",
                    "data-extra": "yes",
                    AlertDialogHeader {
                        AlertDialogTitle { class: "custom-title", "Title" }
                    }
                    AlertDialogDescription { class: "custom-desc", "Description" }
                    AlertDialogFooter {
                        AlertDialogCancel {
                            r#as: |slot: Slot| rsx! { button { class: "custom-cancel", ..slot.attributes, {slot.children} } },
                            "No"
                        }
                        AlertDialogAction {
                            r#as: |slot: Slot| rsx! { button { class: "custom-action", ..slot.attributes, {slot.children} } },
                            "Yes"
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r##"<a href="#archive""##,
            r#"data-slot="alert-dialog-trigger""#,
            r#"id="custom-dialog""#,
            "v-dialog",
            "custom-content",
            r#"data-extra="yes""#,
            "v-section",
            "custom-title",
            "v-body-2",
            "custom-desc",
            "custom-cancel",
            "custom-action",
        ],
    );
}

fn extract_attr(html: &str, marker: &str, attr: &str) -> String {
    let Some(start) = html.rfind(marker) else {
        panic!("marker {marker} missing");
    };
    let Some(tag_start) = html[..start].rfind('<') else {
        panic!("tag start missing");
    };
    let Some(rel_end) = html[start..].find('>') else {
        panic!("tag end missing");
    };
    let tag = &html[tag_start..start + rel_end];
    let needle = format!(r#"{attr}=""#);
    let Some(rel_val) = tag.find(&needle) else {
        panic!("attribute {attr} missing on {tag}");
    };
    let val_start = rel_val + needle.len();
    let Some(rel_quote) = tag[val_start..].find('"') else {
        panic!("closing quote missing on {tag}");
    };
    tag[val_start..val_start + rel_quote].to_owned()
}

#[test]
fn forced_closed_content_keeps_its_own_scrim() {
    let html = render(|| {
        rsx! {
            AlertDialog {
                AlertDialogPortal { force_mount: true,
                    AlertDialogContent {
                        AlertDialogOverlay {}
                        AlertDialogTitle { "Archive?" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="alert-dialog-overlay""#,
            r#"data-slot="alert-dialog-content""#,
            r#"data-state="closed""#,
        ],
    );
}
