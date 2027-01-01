use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut open = use_signal(|| false);
    let mut status = use_signal(|| "Choose an action with the pointer or keyboard.");
    rsx! {
        Command { style: "width:min(100%, 32.5rem)",
            NotebookCommands { on_action: move |next| status.set(next) }
        }
        Meta { role: "status", "{status}" }
        Button {
            variant: ButtonVariant::Outline,
            aria_haspopup: "dialog",
            aria_expanded: if open() { "true" } else { "false" },
            onclick: move |_| open.set(true),
            "Find an action"
        }
        CommandDialog {
            open,
            on_open_change: move |next| open.set(next),
            NotebookCommands {
                on_action: move |next| {
                    status.set(next);
                    open.set(false);
                },
            }
        }
    }
}

#[component]
fn NotebookCommands(on_action: Callback<&'static str>) -> Element {
    rsx! {
        CommandInput { aria_label: "Search commands", placeholder: "Find an action…" }
        CommandList {
            CommandEmpty { "No matching action." }
            CommandGroup { heading: "Notebook",
                CommandItem {
                    value: "New note",
                    on_select: move |_| on_action.call("Created a blank note"),
                    "New note"
                }
                CommandItem {
                    value: "Reading list",
                    on_select: move |_| on_action.call("Opened your reading list"),
                    "Reading list"
                }
                CommandItem {
                    value: "Archive",
                    on_select: move |_| on_action.call("Showing archived notes"),
                    "Archive"
                }
            }
        }
    }
}
