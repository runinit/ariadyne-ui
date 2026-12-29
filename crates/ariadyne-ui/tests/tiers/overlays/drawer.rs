//! Server-rendered markup contract for `Drawer` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn closed_trigger_exposes_drawer_aria_and_omits_content() {
    let html = render(|| {
        rsx! {
            Drawer {
                DrawerTrigger { id: "open", "Open daily reflection" }
                DrawerContent {
                    DrawerTitle { "A moment to reflect" }
                    DrawerDescription { "What was one useful thing you learned today?" }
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
            r#"data-slot="drawer-trigger""#,
            r#"data-part="trigger""#,
            r#"data-drawer-open="""#,
            r#"id="open""#,
        ],
    );
    assert_lacks(
        &html,
        &[
            "aria-controls=",
            r#"role="dialog""#,
            r#"data-slot="drawer-overlay""#,
            "A moment to reflect",
        ],
    );
}

#[test]
fn open_drawer_renders_overlay_content_parts_and_close_button() {
    let html = render(|| {
        rsx! {
            Drawer { default_open: true,
                DrawerTrigger { "Open" }
                DrawerPortal {
                    DrawerContent {
                        show_close_button: true,
                        DrawerHeader {
                            DrawerTitle { "A moment to reflect" }
                        }
                        DrawerDescription { "What was one useful thing you learned today?" }
                        p { "Give yourself a little room to notice." }
                        DrawerFooter {
                            DrawerClose { "Done for now" }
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
            r#"data-slot="drawer-overlay""#,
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
            r#"data-slot="drawer-content""#,
            r#"data-part="content""#,
            "v-drawer",
            r#"data-slot="drawer-header""#,
            r#"data-part="header""#,
            "v-dialog__head",
            r#"data-slot="drawer-title""#,
            r#"data-part="title""#,
            "v-dockpanel__title",
            r#"data-slot="drawer-description""#,
            r#"data-part="description""#,
            "v-body-2",
            r#"data-slot="drawer-footer""#,
            r#"data-part="footer""#,
            "v-dialog__actions",
            r#"data-slot="drawer-close""#,
            r#"data-part="close""#,
            r#"data-close="""#,
            r#"aria-label="Close""#,
            "absolute right-4 top-4",
            ">×<",
        ],
    );

    let overlay_idx = html.find(r#"data-slot="drawer-overlay""#).unwrap();
    let content_idx = html.find(r#"data-slot="drawer-content""#).unwrap();
    assert!(
        overlay_idx < content_idx,
        "overlay must render strictly before content"
    );
}

#[test]
fn caller_overrides_and_as_child_forwarding_work() {
    let html = render(|| {
        rsx! {
            Drawer { open: Some(true),
                DrawerTrigger {
                    r#as: |slot: Slot| rsx! { a { href: "#reflect", ..slot.attributes, {slot.children} } },
                    "Reflect"
                }
                DrawerContent {
                    id: "custom-drawer",
                    class: "custom-class",
                    portal: false,
                    DrawerTitle { id: "custom-title", "Title" }
                    DrawerDescription { id: "custom-desc", "Description" }
                    DrawerFooter {
                        DrawerClose {
                            r#as: |slot: Slot| rsx! { span { role: "button", ..slot.attributes, {slot.children} } },
                            "Done"
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r##"<a href="#reflect""##,
            r#"id="custom-drawer""#,
            "v-drawer custom-class",
            r#"id="custom-title""#,
            r#"id="custom-desc""#,
            r#"<span role="button""#,
        ],
    );
    assert_lacks(&html, &[r#"popover="manual""#, r#"aria-label="Close""#]);
}

#[test]
fn non_modal_drawer_omits_aria_modal_and_overlay_aria_hidden() {
    let html = render(|| {
        rsx! {
            Drawer { default_open: true, modal: false,
                DrawerTrigger { "Open" }
                DrawerContent {
                    DrawerTitle { "Inspector" }
                }
            }
        }
    });
    assert_has(&html, &[r#"role="dialog""#]);
    assert_lacks(&html, &["aria-modal=", "data-aria-hidden="]);
}

#[test]
fn force_mount_keeps_overlay_and_content_mounted_when_closed() {
    let html = render(|| {
        rsx! {
            Drawer {
                DrawerTrigger { "Open" }
                DrawerPortal { force_mount: true,
                    DrawerOverlay {}
                    DrawerContent {
                        DrawerTitle { "Retained" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="drawer-overlay""#,
            r#"data-slot="drawer-content""#,
            r#"data-state="closed""#,
        ],
    );
}
