//! Server-rendered markup contract for `Menubar` and its subcomponents, including checks ported
//! from upstream `tests/rapid-fix-menus.test.ts`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn closed_menubar_exposes_roles_aria_and_omits_content() {
    let html = render(|| {
        rsx! {
            Menubar {
                MenubarMenu { value: "file",
                    MenubarTrigger { id: "file-trigger", "File" }
                    MenubarContent {
                        MenubarItem { text_value: "New", "New" }
                    }
                }
                MenubarMenu { value: "edit",
                    MenubarTrigger { chevron: false, disabled: true, "Edit" }
                    MenubarContent {
                        MenubarItem { "Undo" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"role="menubar""#,
            r#"data-slot="menubar""#,
            r#"data-part="root""#,
            r#"data-orientation="horizontal""#,
            "v-menubar",
            r#"type="button""#,
            r#"role="menuitem""#,
            r#"id="file-trigger""#,
            r#"aria-haspopup="menu""#,
            r#"aria-expanded="false""#,
            r#"data-state="closed""#,
            r#"data-slot="menubar-trigger""#,
            r#"data-part="trigger""#,
            r#"data-menu="""#,
            r#"data-disabled="true""#,
            "v-state-chevron",
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"role="menu""#,
            r#"data-slot="menubar-content""#,
            r#"data-disabled="false""#,
            r#"data-highlighted="false""#,
            r#"data-inset="false""#,
            "aria-controls=",
        ],
    );
}

#[test]
fn open_menubar_renders_portal_content_group_label_separator_shortcut_and_danger() {
    let html = render(|| {
        rsx! {
            Menubar { default_value: "file",
                MenubarMenu { value: "file",
                    MenubarTrigger { "File" }
                    MenubarPortal {
                        MenubarContent {
                            class: "custom-menu",
                            "aria-label": "File actions",
                            MenubarGroup {
                                MenubarLabel { inset: true, "Workspace" }
                                MenubarItem {
                                    text_value: "New",
                                    inset: true,
                                    "New"
                                    MenubarShortcut { "⌘N" }
                                }
                                MenubarSeparator {}
                                MenubarItem {
                                    variant: MenubarItemVariant::Danger,
                                    text_value: "Delete",
                                    "Delete"
                                }
                                MenubarItem { disabled: true, text_value: "Archive", "Archive" }
                            }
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
            r#"data-radix-popper-content-wrapper="""#,
            r#"popover="manual""#,
            r#"role="menu""#,
            r#"aria-orientation="vertical""#,
            r#"aria-label="File actions""#,
            r#"data-slot="menubar-content""#,
            r#"data-part="content""#,
            r#"data-side="bottom""#,
            r#"data-align="start""#,
            "v-menu",
            "custom-menu",
            r#"data-slot="scroll-area""#,
            r#"role="group""#,
            r#"data-slot="menubar-group""#,
            r#"data-slot="menubar-label""#,
            r#"data-part="group""#,
            r#"data-inset="true""#,
            r#"data-slot="menubar-item""#,
            r#"data-part="item""#,
            "-danger",
            r#"role="separator""#,
            r#"data-slot="menubar-separator""#,
            r#"data-part="separator""#,
            r#"data-slot="menubar-shortcut""#,
            "⌘N",
            r#"aria-disabled="true""#,
            r#"data-disabled="true""#,
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"data-disabled="false""#,
            r#"data-highlighted="false""#,
            r#"data-inset="false""#,
        ],
    );
}

#[test]
fn rapid_fix_menus_single_adornment_checkbox_radio_and_as_child() {
    let html = render(|| {
        rsx! {
            Menubar { default_value: "file",
                MenubarMenu { value: "file",
                    MenubarTrigger { "File" }
                    MenubarContent {
                        MenubarItem { text_value: "Save", "Save" }
                        MenubarCheckboxItem {
                            checked: Some(CheckboxState::Checked),
                            text_value: "Show notes",
                            "Show notes"
                        }
                        MenubarRadioGroup { value: Some("weekly".to_owned()),
                            MenubarRadioItem {
                                value: "weekly",
                                text_value: "Weekly",
                                "Weekly"
                            }
                        }
                        MenubarItem {
                            r#as: |slot: Slot| rsx! { a { href: "#notes", ..slot.attributes, {slot.children} } },
                            "Notes"
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"role="menuitemcheckbox""#,
            r#"aria-checked="true""#,
            r#"data-slot="menubar-checkbox-item""#,
            r#"role="menuitemradio""#,
            r#"data-slot="menubar-radiogroup""#,
            r#"data-slot="menubar-radio-item""#,
            r#"data-slot="menubar-item-indicator""#,
            r#"data-icon-name="check""#,
            r#"data-icon-name="dot""#,
            r##"<a href="#notes""##,
            r#"data-icon-name="save""#,
        ],
    );
    // Automatic menu adornments emit exactly 3 single-glyph icons (no background blobs) and none on as-child link.
    assert_eq!(html.matches(r#"data-slot="item-adornment""#).count(), 3);
    assert_eq!(html.matches(r#"data-slot="shape-morph""#).count(), 0);
}

#[test]
fn open_submenu_renders_sub_trigger_and_sub_content_on_right() {
    let html = render(|| {
        rsx! {
            Menubar { default_value: "file",
                MenubarMenu { value: "file",
                    MenubarTrigger { "File" }
                    MenubarContent {
                        MenubarSub { default_open: true,
                            MenubarSubTrigger { inset: true, text_value: "Share", "Share" }
                            MenubarSubContent {
                                MenubarItem { text_value: "Copy link", "Copy link" }
                            }
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="menubar-sub-trigger""#,
            r#"data-slot="menubar-sub-content""#,
            r#"data-side="right""#,
            r#"data-align="start""#,
            r#"data-inset="true""#,
            "Copy link",
        ],
    );
}
