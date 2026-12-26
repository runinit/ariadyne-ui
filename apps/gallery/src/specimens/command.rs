use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut action = use_signal(String::new);
    let mut dialog_open = use_signal(|| false);

    rsx! {
        div { style: "display:grid;gap:16px;max-width:520px;width:100%",
            Command { id: "cmd-main",
                CommandInput { placeholder: "Find an action…" }
                CommandList {
                    CommandEmpty { "No matching action." }
                    CommandGroup { heading: "Notebook".to_string(),
                        CommandItem {
                            id: "cmd-new-note",
                            value: "New note".to_string(),
                            on_select: move |_| action.set("Created a blank note".to_string()),
                            "New note"
                            CommandShortcut { "⌘ N" }
                        }
                        CommandItem {
                            id: "cmd-reading-list",
                            value: "Reading list".to_string(),
                            text_only: true,
                            on_select: move |_| action.set("Opened your reading list".to_string()),
                            "Reading list"
                        }
                        CommandItem {
                            id: "cmd-archive",
                            value: "Archive".to_string(),
                            keywords: vec!["old".to_string(), "hidden".to_string()],
                            disabled: true,
                            text_only: true,
                            on_select: move |_| action.set("Showing archived notes".to_string()),
                            "Archive"
                        }
                    }
                    CommandSeparator {}
                    CommandGroup { heading: "Workspace".to_string(),
                        CommandItem {
                            id: "cmd-settings",
                            value: "Open settings".to_string(),
                            keywords: vec!["preferences".to_string()],
                            on_select: move |_| action.set("Opened workspace settings".to_string()),
                            "Open settings"
                            CommandShortcut { "⌘ ," }
                        }
                        CommandItem {
                            id: "cmd-delete",
                            value: "Delete workspace".to_string(),
                            variant: CommandItemVariant::Danger,
                            text_only: true,
                            on_select: move |_| action.set("Requested workspace deletion".to_string()),
                            "Delete workspace"
                        }
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px",
                p {
                    id: "cmd-status",
                    role: "status",
                    style: "margin:0;font-size:var(--fs-control);color:var(--v-text-2)",
                    if action().is_empty() {
                        "Choose an action with the pointer or keyboard."
                    } else {
                        "{action}"
                    }
                }
                Button {
                    id: "open-palette",
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| dialog_open.set(true),
                    "Open palette"
                }
            }
            CommandDialog {
                open: dialog_open(),
                on_open_change: move |open| dialog_open.set(open),
                CommandInput { placeholder: "Jump to a command…" }
                CommandList {
                    CommandEmpty { "No matching command." }
                    CommandGroup { heading: "Quick actions".to_string(),
                        CommandItem {
                            id: "palette-note",
                            value: "Create note".to_string(),
                            on_select: move |_| {
                                action.set("Created note from palette".to_string());
                                dialog_open.set(false);
                            },
                            "Create note"
                            CommandShortcut { "⌘ N" }
                        }
                        CommandItem {
                            id: "palette-share",
                            value: "Share link".to_string(),
                            text_only: true,
                            on_select: move |_| {
                                action.set("Copied share link".to_string());
                                dialog_open.set(false);
                            },
                            "Share link"
                        }
                    }
                }
            }
        }
    }
}
