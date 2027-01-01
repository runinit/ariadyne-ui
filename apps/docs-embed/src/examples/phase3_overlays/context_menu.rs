use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut pinned = use_signal(|| CheckboxState::Unchecked);
    let mut status = use_signal(|| "Ready");
    let set_pin = use_callback(move |next: CheckboxState| {
        pinned.set(next);
        status.set(if next == CheckboxState::Checked {
            "Example note pinned"
        } else {
            "Example note unpinned"
        });
    });
    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                tabindex: "0",
                "aria-label": "Example note context menu",
                style: "box-sizing:border-box;width:100%;display:grid;align-content:center;padding:clamp(16px, 5vw, 40px);min-height:122px;background:var(--v-paper);border-radius:var(--r-card);cursor:context-menu",
                strong { "Morning note" }
                span { style: "color:var(--v-text-2)", "Right-click or press Shift+F10 for actions." }
            }
            ContextMenuContent {
                aria_label: "Note actions",
                ContextMenuLabel { "Note actions" }
                ContextMenuItem {
                    text_value: "Duplicate",
                    on_select: move |_| status.set("A copy of the example note was created"),
                    "Duplicate"
                }
                ContextMenuSeparator {}
                ContextMenuCheckboxItem {
                    text_value: "Pin note",
                    checked: pinned,
                    on_checked_change: move |next| set_pin.call(next),
                    "Pin note"
                }
            }
        }
        Meta { role: "status", "{status}" }
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            onclick: move |_| set_pin.call(if pinned() == CheckboxState::Checked {
                CheckboxState::Unchecked
            } else {
                CheckboxState::Checked
            }),
            if pinned() == CheckboxState::Checked { "Unpin note" } else { "Pin note" }
        }
    }
}
