use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut status = use_signal(|| "Ready".to_string());
    let mut pinned = use_signal(|| CheckboxState::Checked);
    let mut density = use_signal(|| Some("comfortable".to_string()));

    let zone_style = "display:grid;gap:4px;max-width:340px;width:100%;padding:28px 24px;border:1px dashed var(--v-border);border-radius:var(--r-card);background:var(--v-surface);color:var(--v-text);cursor:context-menu;user-select:none";
    let disabled_style = "display:grid;gap:4px;max-width:220px;width:100%;padding:20px 18px;border:1px dashed var(--v-border);border-radius:var(--r-card);background:var(--v-surface);color:var(--v-text-2);opacity:0.65;cursor:not-allowed;user-select:none";

    rsx! {
        div { style: "display:grid;gap:16px",
            div { style: "display:flex;flex-wrap:wrap;gap:16px;align-items:stretch",
                ContextMenu {
                    ContextMenuTrigger {
                        id: "ctx-trigger",
                        style: zone_style,
                        r#as: move |slot: Slot| rsx! {
                            div {
                                "aria-label": "Example note context menu",
                                ..slot.attributes,
                                {slot.children}
                            }
                        },
                        strong { style: "font-size:15px;font-weight:600", "Morning note" }
                        span { style: "font-size:13px;color:var(--v-text-2)", "Right click or press Shift + F10 for actions." }
                    }
                    ContextMenuPortal {
                        ContextMenuContent { "aria-label": "Note actions",
                            ContextMenuLabel { "Note actions" }
                            ContextMenuGroup {
                                ContextMenuItem {
                                    text_value: "Duplicate".to_string(),
                                    on_select: move |()| status.set("Duplicated".to_string()),
                                    "Duplicate"
                                    ContextMenuShortcut { "⌘D" }
                                }
                                ContextMenuItem {
                                    text_value: "Save".to_string(),
                                    on_select: move |()| status.set("Saved".to_string()),
                                    "Save"
                                    ContextMenuShortcut { "⌘S" }
                                }
                                ContextMenuItem {
                                    disabled: true,
                                    text_value: "Archive".to_string(),
                                    "Archive"
                                }
                            }
                            ContextMenuSeparator {}
                            ContextMenuSub {
                                ContextMenuSubTrigger {
                                    id: "ctx-sub-trigger",
                                    text_value: "Share".to_string(),
                                    "Share"
                                }
                                ContextMenuSubContent { "aria-label": "Share options",
                                    ContextMenuItem {
                                        text_value: "Copy link".to_string(),
                                        on_select: move |()| status.set("Link copied".to_string()),
                                        "Copy link"
                                    }
                                    ContextMenuItem {
                                        text_value: "Export".to_string(),
                                        on_select: move |()| status.set("Exported".to_string()),
                                        "Export"
                                    }
                                }
                            }
                            ContextMenuSeparator {}
                            ContextMenuCheckboxItem {
                                checked: pinned,
                                on_checked_change: move |next| {
                                    pinned.set(next);
                                    status.set(if next == CheckboxState::Checked {
                                        "Pinned".to_string()
                                    } else {
                                        "Unpinned".to_string()
                                    });
                                },
                                text_value: "Pin note".to_string(),
                                "Pin note"
                            }
                            ContextMenuSeparator {}
                            ContextMenuLabel { "Density" }
                            ContextMenuRadioGroup {
                                value: density,
                                on_value_change: move |next: Option<String>| {
                                    status.set(format!("Density: {}", next.as_deref().unwrap_or("none")));
                                    density.set(next);
                                },
                                ContextMenuRadioItem {
                                    value: "comfortable",
                                    text_value: "Comfortable".to_string(),
                                    "Comfortable"
                                }
                                ContextMenuRadioItem {
                                    value: "compact",
                                    text_value: "Compact".to_string(),
                                    "Compact"
                                }
                            }
                            ContextMenuSeparator {}
                            ContextMenuItem {
                                variant: ContextMenuItemVariant::Danger,
                                text_value: "Delete".to_string(),
                                on_select: move |()| status.set("Deleted".to_string()),
                                "Delete"
                            }
                        }
                    }
                }
                ContextMenu {
                    ContextMenuTrigger {
                        id: "ctx-disabled",
                        disabled: true,
                        style: disabled_style,
                        r#as: move |slot: Slot| rsx! {
                            div {
                                ..slot.attributes,
                                {slot.children}
                            }
                        },
                        strong { style: "font-size:14px;font-weight:600", "Read-only" }
                        span { style: "font-size:13px", "Context menu disabled." }
                    }
                    ContextMenuContent {
                        ContextMenuItem { "Hidden" }
                    }
                }
            }
            p {
                id: "ctx-status",
                role: "status",
                style: "margin:0;font-size:13px;color:var(--v-text-2)",
                "{status}"
            }
        }
    }
}
