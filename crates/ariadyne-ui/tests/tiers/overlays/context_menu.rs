//! Server-rendered markup contract for `ContextMenu` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn closed_trigger_exposes_state_and_omits_content() {
    let html = render(|| {
        rsx! {
            ContextMenu {
                ContextMenuTrigger { id: "ctx", "Right-click me" }
                ContextMenuContent {
                    ContextMenuItem { "Duplicate" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<span"#,
            r#"id="ctx""#,
            r#"tabindex="0""#,
            r#"data-slot="context-menu-trigger""#,
            r#"data-part="trigger""#,
            r#"data-context="""#,
            r#"data-state="closed""#,
        ],
    );
    assert_lacks(&html, &[r#"role="menu""#, "Duplicate"]);
}

#[test]
fn disabled_trigger_emits_data_disabled() {
    let html = render(|| {
        let disabled = use_signal(|| true);
        rsx! {
            ContextMenu {
                ContextMenuTrigger { disabled, "Locked" }
                ContextMenuContent {
                    ContextMenuItem { "Edit" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[r#"data-disabled="true""#, r#"data-state="closed""#],
    );
}

#[test]
fn open_menu_renders_items_checkbox_radio_shortcut_separator_and_single_layer_adornments() {
    let html = render(|| {
        rsx! {
            ContextMenu { default_open: true,
                ContextMenuTrigger { "Target" }
                ContextMenuPortal {
                    ContextMenuContent {
                        "aria-label": "Note actions",
                        ContextMenuLabel { "Actions" }
                        ContextMenuGroup {
                            ContextMenuItem { text_value: "Save".to_string(),
                                "Save"
                                ContextMenuShortcut { "Ctrl+S" }
                            }
                            ContextMenuItem {
                                variant: ContextMenuItemVariant::Danger,
                                inset: true,
                                text_value: "Delete".to_string(),
                                "Delete"
                            }
                            ContextMenuItem {
                                disabled: true,
                                text_value: "Archive".to_string(),
                                "Archive"
                            }
                        }
                        ContextMenuSeparator {}
                        ContextMenuCheckboxItem {
                            default_checked: CheckboxState::Checked,
                            text_value: "Show notes".to_string(),
                            "Show notes"
                        }
                        ContextMenuCheckboxItem {
                            checked: CheckboxState::Indeterminate,
                            text_value: "Partial".to_string(),
                            "Partial"
                        }
                        ContextMenuRadioGroup { default_value: "weekly",
                            ContextMenuRadioItem {
                                value: "weekly",
                                text_value: "Weekly".to_string(),
                                "Weekly"
                            }
                            ContextMenuRadioItem {
                                value: "daily",
                                text_value: "Daily".to_string(),
                                "Daily"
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
            r#"data-radix-popper-content-wrapper="""#,
            r#"popover="manual""#,
            r#"role="menu""#,
            r#"aria-orientation="vertical""#,
            r#"aria-label="Note actions""#,
            r#"data-slot="context-menu-content""#,
            r#"data-part="content""#,
            r#"data-state="open""#,
            r#"data-side="right""#,
            r#"data-align="start""#,
            r#"data-radix-menu-content="""#,
            r#"data-slot="context-menu-label""#,
            r#"data-slot="context-menu-group""#,
            r#"data-slot="context-menu-radiogroup""#,
            r#"role="group""#,
            r#"role="separator""#,
            r#"aria-orientation="horizontal""#,
            r#"data-slot="context-menu-separator""#,
            r#"data-slot="context-menu-shortcut""#,
            "Ctrl+S",
            "v-menu__item -danger",
            r#"data-inset="true""#,
            r#"data-disabled="true""#,
            r#"aria-disabled="true""#,
            r#"role="menuitemcheckbox""#,
            r#"aria-checked="true""#,
            r#"aria-checked="mixed""#,
            r#"data-state="checked""#,
            r#"data-state="indeterminate""#,
            r#"data-state="unchecked""#,
            r#"role="menuitemradio""#,
            r#"data-slot="context-menu-item-indicator""#,
            r#"data-icon-name="check""#,
            r#"data-icon-name="dot""#,
            r#"data-icon-name="save""#,
            r#"data-icon-name="trash-2""#,
        ],
    );
    // Single-layer menu adornments must not render a background shape blob by default.
    assert_lacks(
        &html,
        &[
            r#"data-slot="shape-morph""#,
            r#"data-disabled="false""#,
            r#"data-highlighted="false""#,
            r#"data-inset="false""#,
        ],
    );
}

#[test]
fn open_submenu_renders_trigger_and_content_aria_relationship() {
    let html = render(|| {
        rsx! {
            ContextMenu { default_open: true,
                ContextMenuTrigger { "Target" }
                ContextMenuContent {
                    ContextMenuSub { default_open: true,
                        ContextMenuSubTrigger {
                            text_value: "Share".to_string(),
                            "Share"
                        }
                        ContextMenuSubContent {
                            ContextMenuItem {
                                text_value: "Copy link".to_string(),
                                "Copy link"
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
            r#"data-slot="context-menu-sub-trigger""#,
            "data-open=true",
            r#"aria-haspopup="menu""#,
            r#"aria-expanded="true""#,
            "aria-controls=",
            r#"data-slot="context-menu-sub-content""#,
            "aria-labelledby=",
            r#"data-state="open""#,
            "Copy link",
            r#"data-icon-name="share-2""#,
            r#"data-icon-name="copy""#,
        ],
    );
}

#[test]
fn caller_overrides_and_as_child_and_inline_mode() {
    let html = render(|| {
        rsx! {
            ContextMenu { open: true,
                ContextMenuTrigger {
                    oncontextmenu: |_: MouseEvent| {},
                    onkeydown: |_: KeyboardEvent| {},
                    r#as: |slot: Slot| rsx! { div { class: "custom-zone", ..slot.attributes, {slot.children} } },
                    "Zone"
                }
                ContextMenuContent {
                    portal: false,
                    id: "caller-menu",
                    class: "caller-class",
                    "data-side": "left",
                    ContextMenuItem {
                        r#as: |slot: Slot| rsx! { a { href: "#notes", ..slot.attributes, {slot.children} } },
                        "Notes"
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div class="custom-zone""#,
            r#"id="caller-menu""#,
            "v-menu",
            "caller-class",
            r#"data-side="left""#,
            r##"<a href="#notes""##,
            r#"role="menuitem""#,
        ],
    );
    assert_lacks(
        &html,
        &[r#"popover="manual""#, r#"data-slot="item-adornment""#],
    );
}

#[test]
fn closed_portal_force_mount_keeps_content_in_dom() {
    let html = render(|| {
        rsx! {
            ContextMenu {
                ContextMenuTrigger { "Target" }
                ContextMenuPortal { force_mount: true,
                    ContextMenuContent {
                        ContextMenuItem { "Mounted while closed" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="context-menu-content""#,
            r#"data-state="closed""#,
            "Mounted while closed",
        ],
    );
}
