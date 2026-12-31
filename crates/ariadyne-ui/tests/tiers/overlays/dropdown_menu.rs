//! Markup contract tests for `DropdownMenu` and its subcomponents.

use crate::common;

use ariadyne_ui::{AsChild, Slot, ui::*};
use dioxus::prelude::*;

#[test]
fn closed_trigger_exposes_menu_aria_and_omits_content() {
    fn app() -> Element {
        rsx! {
            DropdownMenu {
                DropdownMenuTrigger { chevron: true, id: "trig", "Actions" }
                DropdownMenuContent {
                    DropdownMenuItem { "Duplicate" }
                }
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            r#"id="trig""#,
            r#"type="button""#,
            r#"aria-haspopup="menu""#,
            r#"aria-expanded="false""#,
            r#"data-state="closed""#,
            r#"data-slot="dropdown-menu-trigger""#,
            r#"data-part="trigger""#,
            r#"data-menu="""#,
            "v-state-chevron",
            "data-open=false",
        ],
    );
    common::assert_lacks(
        &html,
        &[r#"role="menu""#, r#"aria-controls="#, "data-disabled="],
    );
}

#[test]
fn disabled_trigger_sets_disabled_and_data_disabled_true() {
    fn app() -> Element {
        rsx! {
            DropdownMenu {
                DropdownMenuTrigger { disabled: true, "Actions" }
                DropdownMenuContent {
                    DropdownMenuItem { "Duplicate" }
                }
            }
        }
    }
    let html = common::render(app);
    common::assert_has(&html, &[r#"data-disabled="true""#, "disabled="]);
}

#[test]
fn open_menu_renders_roles_aria_states_adornments_and_submenu() {
    fn app() -> Element {
        rsx! {
            DropdownMenu { default_open: true,
                DropdownMenuTrigger { chevron: true, "Actions" }
                DropdownMenuPortal {
                    DropdownMenuContent {
                        class: "custom-menu",
                        "aria-label": "Note actions",
                        DropdownMenuGroup {
                            DropdownMenuLabel { inset: true, "Morning note" }
                            DropdownMenuItem {
                                adornment_id: "Duplicate",
                                "Duplicate"
                                DropdownMenuShortcut { "⌘D" }
                            }
                            DropdownMenuItem {
                                variant: DropdownMenuItemVariant::Danger,
                                inset: true,
                                adornment: ItemAdornmentValue::None,
                                "Delete"
                            }
                            DropdownMenuItem {
                                disabled: true,
                                "Archive"
                            }
                        }
                        DropdownMenuCheckboxItem {
                            default_checked: CheckboxState::Checked,
                            adornment_id: "Pin note",
                            "Pin note"
                        }
                        DropdownMenuCheckboxItem {
                            default_checked: CheckboxState::Unchecked,
                            "Show preview"
                        }
                        DropdownMenuCheckboxItem {
                            checked: CheckboxState::Indeterminate,
                            "Select all"
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuRadioGroup { default_value: "cozy",
                            DropdownMenuRadioItem { value: "cozy", "Cozy" }
                            DropdownMenuRadioItem { value: "compact", "Compact" }
                        }
                        DropdownMenuSub { default_open: true,
                            DropdownMenuSubTrigger { "Share" }
                            DropdownMenuSubContent {
                                DropdownMenuItem { adornment_id: "Copy link", "Copy link" }
                            }
                        }
                    }
                }
            }
        }
    }
    let html = common::render(app);
    assert_eq!(html.matches("data-open=true").count(), 2, "{html}");
    common::assert_lacks(
        &html,
        &[
            "data-surface-cut",
            "data-surface-role",
            r#"data-slot="surface-face""#,
        ],
    );
    common::assert_has(
        &html,
        &[
            r#"aria-expanded="true""#,
            r#"aria-controls="cojeev-dropdown-menu-content-"#,
            r#"data-radix-popper-content-wrapper="""#,
            r#"popover="manual""#,
            r#"role="menu""#,
            r#"aria-orientation="vertical""#,
            r#"aria-labelledby="cojeev-dropdown-menu-trigger-"#,
            r#"dir="ltr""#,
            r#"data-slot="dropdown-menu-content""#,
            r#"data-part="content""#,
            r#"data-state="open""#,
            r#"data-radix-menu-content="""#,
            "v-menu",
            "custom-menu",
            r#"aria-label="Note actions""#,
            "v-list-scroll",
            r#"role="group""#,
            r#"data-slot="dropdown-menu-group""#,
            r#"data-slot="dropdown-menu-label""#,
            r#"data-inset="true""#,
            r#"data-slot="dropdown-menu-item""#,
            r#"data-slot="dropdown-menu-shortcut""#,
            "⌘D",
            "v-menu__item -danger",
            r#"data-disabled="true""#,
            r#"aria-disabled="true""#,
            r#"role="menuitemcheckbox""#,
            r#"aria-checked="true""#,
            r#"aria-checked="false""#,
            r#"aria-checked="mixed""#,
            r#"data-state="checked""#,
            r#"data-state="unchecked""#,
            r#"data-state="indeterminate""#,
            r#"role="separator""#,
            r#"aria-orientation="horizontal""#,
            r#"data-slot="dropdown-menu-separator""#,
            r#"data-slot="dropdown-menu-radiogroup""#,
            r#"role="menuitemradio""#,
            r#"data-slot="dropdown-menu-item-indicator""#,
            r#"data-icon-name="check""#,
            r#"data-icon-name="dot""#,
            r#"data-slot="dropdown-menu-sub-trigger""#,
            r#"data-slot="dropdown-menu-sub-content""#,
            r#"data-icon-name="copy""#,
        ],
    );
    // Single-layer menu adornment: glyph only, never stacked over a shape silhouette by default.
    common::assert_lacks(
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
fn menu_item_silhouette_override_and_as_child_slot() {
    fn app() -> Element {
        rsx! {
            DropdownMenu { default_open: true,
                DropdownMenuTrigger {
                    r#as: AsChild::new(|slot: Slot| rsx! {
                        a { href: "#menu", ..slot.attributes, {slot.children} }
                    }),
                    "Open"
                }
                DropdownMenuContent {
                    DropdownMenuItem {
                        adornment_id: "Save",
                        adornment: ItemAdornmentValue::Config(ItemAdornmentConfig {
                            show_background: Some(true),
                            ..ItemAdornmentConfig::default()
                        }),
                        "Save"
                    }
                    DropdownMenuItem {
                        has_visual: true,
                        r#as: AsChild::new(|slot: Slot| rsx! {
                            a { href: "#notes", ..slot.attributes, {slot.children} }
                        }),
                        "Notes"
                    }
                }
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            r##"<a href="#menu""##,
            r#"data-slot="dropdown-menu-trigger""#,
            r#"data-slot="shape-morph""#,
            r##"<a href="#notes""##,
            r#"role="menuitem""#,
        ],
    );
    // Silhouette override hides the icon layer.
    common::assert_lacks(&html, &[r#"data-icon-name="save""#]);
}

#[test]
fn root_and_submenu_paint_outside_the_scroll_area_and_override_independently() {
    let html = common::render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                DropdownMenu { default_open: true,
                    DropdownMenuContent {
                        DropdownMenuSub { default_open: true,
                            DropdownMenuSubTrigger { "Share" }
                            DropdownMenuSubContent { DropdownMenuItem { "Copy" } }
                        }
                    }
                }
            }
        }
    });
    let panels: Vec<_> = html.split(r#"class="v-menu""#).skip(1).collect();
    assert_eq!(panels.len(), 2);
    for panel in panels {
        let (shell, list) = panel.split_once("v-list-scroll").unwrap();
        common::assert_has(
            shell,
            &[
                r#"data-surface-role="overlay""#,
                r#"data-surface-cut="true""#,
                r#"data-slot="surface-face""#,
                r#"data-morph="none""#,
                "--v-cut-se:20px",
            ],
        );
        common::assert_lacks(list, &[r#"data-slot="surface-face""#]);
    }

    let local = common::render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                DropdownMenu { default_open: true,
                    DropdownMenuContent { surface: SurfaceStyle::soft(),
                        DropdownMenuSub { default_open: true,
                            DropdownMenuSubTrigger { "Share" }
                            DropdownMenuSubContent { surface: SurfaceStyle::round(),
                                DropdownMenuItem { "Copy" }
                            }
                        }
                    }
                }
            }
        }
    });
    common::assert_has(
        &local,
        &["--v-control-radius:8px", "--v-control-radius:20px"],
    );
    common::assert_lacks(&local, &["data-surface-cut", "surface-face"]);
}
