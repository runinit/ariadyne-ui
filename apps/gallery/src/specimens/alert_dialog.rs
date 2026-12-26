use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut archived = use_signal(|| false);
    let mut deleted = use_signal(|| false);
    let row = "display:flex;flex-wrap:wrap;gap:16px;align-items:center";
    let stack = "display:grid;gap:12px;justify-items:start;min-width:0";
    let status = "font-size:13px;color:var(--v-text-2)";
    let plain_trigger = "padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer";
    rsx! {
        div { style: row,
            div { style: stack,
                AlertDialog {
                    AlertDialogTrigger {
                        r#as: |slot: Slot| rsx! {
                            Button {
                                id: "open",
                                variant: ButtonVariant::Danger,
                                attributes: slot.attributes,
                                {slot.children}
                            }
                        },
                        "Archive example note"
                    }
                    AlertDialogContent {
                        AlertDialogHeader {
                            AlertDialogTitle { "Archive this note?" }
                        }
                        AlertDialogDescription {
                            "The note will move to the archive in this example. You can restore it below."
                        }
                        AlertDialogFooter {
                            AlertDialogCancel { "Keep note" }
                            AlertDialogAction {
                                onclick: move |_| archived.set(true),
                                "Archive note"
                            }
                        }
                    }
                }
                p { id: "status", role: "status", style: status,
                    if archived() { "Example note archived." } else { "Example note is in your notebook." }
                }
                if archived() {
                    Button {
                        id: "restore",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| archived.set(false),
                        "Restore note"
                    }
                }
            }
            div { style: stack,
                AlertDialog {
                    AlertDialogTrigger {
                        id: "open-close-btn",
                        style: plain_trigger,
                        "Delete project"
                    }
                    AlertDialogContent { show_close_button: true,
                        AlertDialogHeader {
                            AlertDialogTitle { "Delete project?" }
                        }
                        AlertDialogDescription {
                            "This permanently removes the project and its local snapshots."
                        }
                        AlertDialogFooter {
                            AlertDialogAction {
                                onclick: move |_| deleted.set(true),
                                "Delete project"
                            }
                        }
                    }
                }
                p { id: "delete-status", role: "status", style: status,
                    if deleted() { "Project deleted." } else { "Project is active." }
                }
            }
        }
    }
}
