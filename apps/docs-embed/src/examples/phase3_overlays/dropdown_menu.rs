use ariadyne_ui::{Slot, ui::{Meta, *}};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut pinned = use_signal(|| CheckboxState::Unchecked);
    let mut duplicated = use_signal(|| false);
    let mut sort = use_signal(|| Some("Title".to_string()));
    let current = sort().unwrap_or_else(|| "Title".to_string());
    let status = if duplicated() {
        "Example note duplicated"
    } else if pinned() == CheckboxState::Checked {
        "Note pinned"
    } else {
        "Note unpinned"
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                r#as: move |slot: Slot| rsx! {
                    Button { variant: ButtonVariant::Secondary, attributes: slot.attributes, {slot.children} }
                },
                chevron: true,
                "Note actions"
            }
            DropdownMenuContent {
                aria_label: "Note actions",
                DropdownMenuLabel { "Morning note" }
                DropdownMenuItem {
                    text_value: "Duplicate",
                    on_select: move |_| duplicated.set(true),
                    "Duplicate"
                }
                DropdownMenuCheckboxItem {
                    checked: pinned,
                    text_value: "Pin note",
                    on_checked_change: move |next| {
                        pinned.set(next);
                        duplicated.set(false);
                    },
                    "Pin note"
                }
                DropdownMenuSeparator {}
                DropdownMenuItem { disabled: true, "Share link · unavailable in example" }
            }
        }
        Meta { role: "status", "{status}" }
        DropdownMenu {
            DropdownMenuTrigger {
                r#as: move |slot: Slot| rsx! {
                    Button { variant: ButtonVariant::Outline, attributes: slot.attributes, {slot.children} }
                },
                chevron: true,
                "Sort notes"
            }
            DropdownMenuContent {
                aria_label: "Sort notes",
                DropdownMenuRadioGroup {
                    value: sort,
                    on_value_change: move |next: Option<String>| {
                        if let Some(order) = next {
                            sort.set(Some(order));
                        }
                    },
                    for order in ["Title", "Last edited", "Created", "Word count"] {
                        DropdownMenuRadioItem {
                            key: "{order}",
                            value: order,
                            text_value: order,
                            "{order}"
                        }
                    }
                }
            }
        }
        Meta { role: "status", "Sorted by {current}" }
    }
}
