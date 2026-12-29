use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut pinned = use_signal(|| CheckboxState::Checked);
    let mut density = use_signal(|| Some("cozy".to_string()));
    let mut status = use_signal(|| "Ready".to_string());

    let row = "display:flex;flex-wrap:wrap;gap:16px;align-items:center";
    let trigger_style = "display:inline-flex;align-items:center;gap:8px;padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer;font-size:var(--fs-control)";

    rsx! {
        div { style: "display:grid;gap:12px;min-width:0",
            div { style: row,
                DropdownMenu {
                    DropdownMenuTrigger { id: "open", chevron: true, style: trigger_style, "Note actions" }
                    DropdownMenuPortal {
                        DropdownMenuContent { "aria-label": "Note actions",
                            DropdownMenuGroup {
                                DropdownMenuLabel { "Morning note" }
                                DropdownMenuItem {
                                    id: "item-duplicate",
                                    adornment_id: "Duplicate",
                                    text_value: "Duplicate",
                                    on_select: move |()| status.set("Duplicated".to_string()),
                                    "Duplicate"
                                    DropdownMenuShortcut { "⌘D" }
                                }
                                DropdownMenuItem {
                                    id: "item-rename",
                                    inset: true,
                                    adornment: ItemAdornmentValue::None,
                                    text_value: "Rename",
                                    on_select: move |()| status.set("Renamed".to_string()),
                                    "Rename"
                                }
                            }
                            DropdownMenuCheckboxItem {
                                id: "chk-pin",
                                checked: pinned,
                                on_checked_change: move |next| {
                                    pinned.set(next);
                                    status.set(if next == CheckboxState::Checked {
                                        "Pinned".to_string()
                                    } else {
                                        "Unpinned".to_string()
                                    });
                                },
                                adornment_id: "Pin note",
                                text_value: "Pin note",
                                "Pin note"
                            }
                            DropdownMenuSeparator {}
                            DropdownMenuRadioGroup {
                                value: density,
                                on_value_change: move |next: Option<String>| {
                                    status.set(format!("Density: {}", next.as_deref().unwrap_or("none")));
                                    density.set(next);
                                },
                                DropdownMenuRadioItem {
                                    id: "radio-cozy",
                                    value: "cozy",
                                    adornment_id: "Cozy",
                                    text_value: "Cozy",
                                    "Cozy"
                                }
                                DropdownMenuRadioItem {
                                    id: "radio-compact",
                                    value: "compact",
                                    adornment_id: "Compact",
                                    text_value: "Compact",
                                    "Compact"
                                }
                            }
                            DropdownMenuSeparator {}
                            DropdownMenuSub {
                                DropdownMenuSubTrigger {
                                    id: "sub-share",
                                    adornment_id: "Share",
                                    text_value: "Share",
                                    "Share"
                                }
                                DropdownMenuSubContent {
                                    DropdownMenuItem {
                                        id: "sub-copy",
                                        adornment_id: "Copy link",
                                        text_value: "Copy link",
                                        on_select: move |()| status.set("Copied link".to_string()),
                                        "Copy link"
                                    }
                                    DropdownMenuItem {
                                        id: "sub-export",
                                        adornment_id: "Export PDF",
                                        text_value: "Export PDF",
                                        on_select: move |()| status.set("Exported PDF".to_string()),
                                        "Export PDF"
                                    }
                                }
                            }
                            DropdownMenuSeparator {}
                            DropdownMenuItem {
                                id: "item-disabled",
                                disabled: true,
                                adornment_id: "Archive",
                                text_value: "Archive",
                                "Archive"
                            }
                            DropdownMenuItem {
                                id: "item-delete",
                                variant: DropdownMenuItemVariant::Danger,
                                adornment_id: "Delete",
                                text_value: "Delete",
                                on_select: move |()| status.set("Deleted".to_string()),
                                "Delete"
                            }
                        }
                    }
                }
                DropdownMenu {
                    DropdownMenuTrigger {
                        id: "open-edge",
                        style: "margin-left:auto;display:inline-flex;align-items:center;gap:8px;padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer;font-size:var(--fs-control)",
                        "Edge"
                    }
                    DropdownMenuContent { side: Side::Top, align: Align::End, collision_padding: Padding::all(12.0),
                        DropdownMenuItem {
                            adornment_id: "Settings",
                            text_value: "Settings",
                            "Settings"
                        }
                    }
                }
            }
            p {
                id: "status",
                role: "status",
                style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                "{status}"
            }
        }
    }
}
