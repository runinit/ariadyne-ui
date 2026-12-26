use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut status = use_signal(|| "Ready".to_owned());
    let mut compact = use_signal(|| true);
    let mut sidebar = use_signal(|| false);
    let mut density = use_signal(|| "comfortable".to_owned());

    let compact_state = use_memo(move || {
        Some(if compact() {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        })
    });
    let sidebar_state = use_memo(move || {
        Some(if sidebar() {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        })
    });

    rsx! {
        div { style: "display:grid;gap:16px;justify-items:start",
            Menubar { id: "main-menubar",
                MenubarMenu { value: "file",
                    MenubarTrigger { id: "trigger-file", "File" }
                    MenubarPortal {
                        MenubarContent { id: "content-file",
                            MenubarItem {
                                id: "item-new",
                                text_value: "New notebook",
                                on_select: move |_| status.set("New notebook".to_owned()),
                                "New notebook"
                                MenubarShortcut { "⌘N" }
                            }
                            MenubarItem {
                                id: "item-save",
                                text_value: "Save",
                                on_select: move |_| status.set("Saved".to_owned()),
                                "Save"
                            }
                            MenubarSub {
                                MenubarSubTrigger { id: "sub-share", text_value: "Share", "Share" }
                                MenubarSubContent { id: "sub-share-content",
                                    MenubarItem {
                                        id: "item-copy-link",
                                        text_value: "Copy link",
                                        on_select: move |_| status.set("Copied link".to_owned()),
                                        "Copy link"
                                    }
                                    MenubarItem {
                                        id: "item-export",
                                        text_value: "Export PDF",
                                        on_select: move |_| status.set("Exported PDF".to_owned()),
                                        "Export PDF"
                                    }
                                }
                            }
                            MenubarSeparator {}
                            MenubarItem {
                                id: "item-archive",
                                disabled: true,
                                text_value: "Archive",
                                "Archive"
                            }
                            MenubarItem {
                                id: "item-delete",
                                variant: MenubarItemVariant::Danger,
                                inset: true,
                                text_value: "Delete",
                                on_select: move |_| status.set("Deleted".to_owned()),
                                "Delete"
                            }
                        }
                    }
                }
                MenubarMenu { value: "edit",
                    MenubarTrigger { id: "trigger-edit", "Edit" }
                    MenubarContent { id: "content-edit",
                        MenubarGroup {
                            MenubarLabel { "Selection" }
                            MenubarItem {
                                id: "item-undo",
                                text_value: "Undo",
                                on_select: move |_| status.set("Undo".to_owned()),
                                "Undo"
                            }
                            MenubarItem {
                                id: "item-duplicate",
                                text_value: "Duplicate",
                                on_select: move |_| status.set("Duplicate".to_owned()),
                                "Duplicate"
                            }
                        }
                    }
                }
                MenubarMenu { value: "view",
                    MenubarTrigger { id: "trigger-view", "View" }
                    MenubarContent { id: "content-view",
                        MenubarCheckboxItem {
                            id: "item-compact",
                            checked: compact_state,
                            text_value: "Compact view",
                            on_checked_change: move |next| {
                                let on = next == CheckboxState::Checked;
                                compact.set(on);
                                status.set(if on { "Compact on" } else { "Compact off" }.to_owned());
                            },
                            "Compact view"
                        }
                        MenubarCheckboxItem {
                            id: "item-sidebar",
                            checked: sidebar_state,
                            text_value: "Show sidebar",
                            on_checked_change: move |next| {
                                let on = next == CheckboxState::Checked;
                                sidebar.set(on);
                                status.set(if on { "Sidebar on" } else { "Sidebar off" }.to_owned());
                            },
                            "Show sidebar"
                        }
                        MenubarSeparator {}
                        MenubarLabel { "Density" }
                        MenubarRadioGroup {
                            value: Some(density()),
                            on_value_change: move |next: String| {
                                status.set(format!("Density: {next}"));
                                density.set(next);
                            },
                            MenubarRadioItem {
                                id: "radio-comfortable",
                                value: "comfortable",
                                text_value: "Comfortable",
                                "Comfortable"
                            }
                            MenubarRadioItem {
                                id: "radio-compact",
                                value: "compact",
                                text_value: "Compact",
                                "Compact"
                            }
                        }
                    }
                }
                MenubarMenu { value: "help",
                    MenubarTrigger { id: "trigger-help", disabled: true, chevron: false, "Help" }
                    MenubarContent {
                        MenubarItem { text_value: "Docs", "Docs" }
                    }
                }
            }
            p {
                id: "menubar-status",
                role: "status",
                style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                "{status}"
            }
        }
    }
}
