//! Server-rendered markup contract for `Sheet` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn closed_trigger_exposes_dialog_aria_and_omits_content() {
    let html = render(|| {
        rsx! {
            Sheet {
                SheetTrigger { id: "open-sheet", "Workspace preferences" }
                SheetContent {
                    SheetTitle { "Make yourself at home" }
                    SheetDescription { "A few preferences for this workspace." }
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
            r#"data-slot="sheet-trigger""#,
            r#"data-part="trigger""#,
            r#"data-sheet-open="""#,
            r#"id="open-sheet""#,
        ],
    );
    assert_lacks(
        &html,
        &[
            "aria-controls=",
            r#"role="dialog""#,
            r#"data-slot="sheet-overlay""#,
            "Make yourself at home",
        ],
    );
}

#[test]
fn open_sheet_renders_overlay_content_close_and_default_end_side() {
    let html = render(|| {
        rsx! {
            Sheet { default_open: true,
                SheetTrigger { "Open" }
                SheetPortal {
                    SheetContent {
                        show_close_button: true,
                        SheetHeader {
                            SheetTitle { "Make yourself at home" }
                        }
                        SheetDescription { "A few preferences for this workspace." }
                        SheetFooter {
                            SheetClose { "Done" }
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
            r#"data-slot="sheet-overlay""#,
            r#"data-part="overlay""#,
            r#"data-state="open""#,
            r#"data-aria-hidden="true""#,
            r#"aria-hidden="true""#,
            "v-scrim",
            r#"popover="manual""#,
            r#"pointer-events:auto"#,
            r#"role="dialog""#,
            r#"aria-modal="true""#,
            "aria-labelledby=",
            r#"tabindex="-1""#,
            r#"data-slot="sheet-content""#,
            r#"data-part="content""#,
            r#"data-side="end""#,
            r#"dir="ltr""#,
            "v-sheet",
            r#"data-slot="sheet-header""#,
            r#"data-part="header""#,
            "v-dialog__head",
            r#"data-slot="sheet-title""#,
            r#"data-part="title""#,
            "v-section",
            r#"data-slot="sheet-description""#,
            r#"data-part="description""#,
            "v-body-2",
            r#"data-slot="sheet-footer""#,
            r#"data-part="footer""#,
            "v-dialog__actions",
            r#"data-slot="sheet-close""#,
            r#"data-part="close""#,
            r#"data-close="""#,
            r#"aria-label="Close""#,
            "absolute right-4 top-4",
            "×",
        ],
    );
    assert_lacks(&html, &["data-appearance=", "data-morph=", "data-r="]);
}

#[test]
fn sheet_follows_direction_provider_and_explicit_dir_override() {
    let inherited = render(|| {
        rsx! {
            DirectionProvider { dir: TextDirection::Rtl,
                Sheet { open: Some(true),
                    SheetContent { side: SheetSide::Start,
                        SheetTitle { "RTL Start" }
                    }
                }
            }
        }
    });
    assert_has(&inherited, &[r#"data-side="start""#, r#"dir="rtl""#]);

    let overridden = render(|| {
        rsx! {
            DirectionProvider { dir: TextDirection::Rtl,
                Sheet { open: Some(true),
                    SheetContent {
                        side: SheetSide::End,
                        dir: TextDirection::Ltr,
                        SheetTitle { "LTR override" }
                    }
                }
            }
        }
    });
    assert_has(&overridden, &[r#"data-side="end""#, r#"dir="ltr""#]);
}

#[test]
fn caller_overrides_as_child_and_non_modal_mode() {
    let html = render(|| {
        rsx! {
            Sheet { default_open: true, modal: false,
                SheetTrigger {
                    r#as: |slot: Slot| rsx! { a { href: "#prefs", ..slot.attributes, {slot.children} } },
                    "Open"
                }
                SheetContent {
                    id: "custom-sheet",
                    class: "custom-class",
                    portal: false,
                    SheetTitle { "Inspector" }
                    SheetFooter {
                        SheetClose {
                            r#as: |slot: Slot| rsx! { span { role: "button", ..slot.attributes, {slot.children} } },
                            "Dismiss"
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r##"<a href="#prefs""##,
            r#"id="custom-sheet""#,
            "v-sheet custom-class",
            r#"role="dialog""#,
            r#"<span role="button""#,
        ],
    );
    assert_lacks(
        &html,
        &[
            "aria-modal=",
            "data-aria-hidden=",
            "popover=",
            r#"aria-label="Close""#,
        ],
    );
}

#[test]
fn force_mount_keeps_overlay_and_content_mounted_when_closed() {
    let html = render(|| {
        rsx! {
            Sheet {
                SheetTrigger { "Open" }
                SheetPortal { force_mount: true,
                    SheetOverlay {}
                    SheetContent {
                        SheetTitle { "Retained" }
                        SheetDescription { "Stays mounted while closed." }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="sheet-overlay""#,
            r#"data-slot="sheet-content""#,
            r#"data-state="closed""#,
            r#"role="dialog""#,
            r#"aria-modal="true""#,
            "aria-labelledby=",
        ],
    );
}
