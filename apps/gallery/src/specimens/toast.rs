use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut actionable_open = use_signal(|| true);
    let mut plain_open = use_signal(|| false);
    let mut status = use_signal(|| "Example note saved on this page.");

    rsx! {
        ToastProvider {
            div { class: "v-toast-demo",
                div { style: "display: flex; flex-wrap: wrap; gap: var(--s-2); align-items: center;",
                    Button {
                        id: "toast-save",
                        onclick: move |_| {
                            status.set("Example note saved on this page.");
                            actionable_open.set(true);
                        },
                        "Save example note"
                    }
                    Button {
                        id: "toast-plain-trigger",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| {
                            plain_open.toggle();
                        },
                        "Toggle plain toast"
                    }
                    span {
                        id: "toast-status",
                        class: "v-toast-demo__status",
                        role: "status",
                        "{status}"
                    }
                }
                Toast {
                    id: "toast-compact",
                    appearance: ToastAppearance::Compact,
                    variant: ToastVariant::Cream,
                    durable: true,
                    ToastIndicator {}
                    ToastTitle { "Note kept" }
                    ToastClose { id: "toast-compact-close", "aria-label": "Dismiss notification" }
                }
                Toast {
                    id: "toast-actionable",
                    appearance: ToastAppearance::Actionable,
                    durable: true,
                    open: Some(actionable_open()),
                    on_open_change: move |next| actionable_open.set(next),
                    ToastIndicator {}
                    ToastTitle { "Note saved" }
                    ToastDescription { "One small thought is ready for you to return to." }
                    ToastAction {
                        id: "toast-action-undo",
                        alt_text: "Undo saving this example note",
                        onclick: move |_| {
                            status.set("Save undone. Your example note is not saved.");
                        },
                        "Undo"
                    }
                    ToastClose { id: "toast-action-close", "aria-label": "Dismiss notification" }
                }
                Toast {
                    id: "toast-receipt",
                    appearance: ToastAppearance::Receipt,
                    variant: ToastVariant::Danger,
                    durable: true,
                    ToastIndicator {}
                    ToastTitle { "Sync interrupted" }
                    ToastDescription { "Field notes.md" }
                    div { class: "v-toast__receipt",
                        span {
                            "Destination"
                            strong { "Personal notebook" }
                        }
                        span {
                            "Storage"
                            strong { "Local example only" }
                        }
                    }
                    ToastClose { id: "toast-receipt-close", "aria-label": "Dismiss notification" }
                }
                Toast {
                    id: "toast-plain",
                    durable: true,
                    open: Some(plain_open()),
                    on_open_change: move |next| plain_open.set(next),
                    ToastTitle { "Saved" }
                    ToastDescription { "Default bar layout." }
                    ToastClose { id: "toast-plain-close", "aria-label": "Dismiss notification" }
                }
                ToastViewport { class: "v-toast-demo__viewport" }
            }
        }
    }
}
