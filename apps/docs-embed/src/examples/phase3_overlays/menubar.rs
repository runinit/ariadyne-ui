use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut status = use_signal(|| "Choose a menu action.");
    let mut compact = use_signal(|| CheckboxState::Unchecked);
    rsx! {
        Menubar { aria_label: "Notebook commands", style: "display:flex;width:100%;box-sizing:border-box",
            MenubarMenu { value: "notebook",
                MenubarTrigger { "Notebook" }
                MenubarContent {
                    MenubarItem {
                        text_value: "New notebook",
                        on_select: move |_| status.set("New notebook created in the example"),
                        "New notebook"
                    }
                    MenubarItem {
                        text_value: "Rename",
                        on_select: move |_| status.set("Example notebook renamed"),
                        "Rename"
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        text_value: "Save",
                        on_select: move |_| status.set("Saved"),
                        "Save"
                    }
                    MenubarItem {
                        text_value: "Undo",
                        on_select: move |_| status.set("Undone"),
                        "Undo"
                    }
                }
            }
            MenubarMenu { value: "view",
                MenubarTrigger { "View" }
                MenubarContent {
                    MenubarCheckboxItem {
                        text_value: "Compact view",
                        checked: compact,
                        on_checked_change: move |next| {
                            compact.set(next);
                            status.set(if next == CheckboxState::Checked { "Compact view on" } else { "Compact view off" });
                        },
                        "Compact view"
                    }
                }
            }
        }
        Meta { role: "status", "{status}" }
    }
}
