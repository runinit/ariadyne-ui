use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut saved = use_signal(|| false);
    let mut open_close_btn = use_signal(|| false);
    let plain_trigger = "padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer";

    rsx! {
        div { style: "display:grid;gap:12px",
            div { style: "display:flex;flex-wrap:wrap;gap:12px;align-items:center",
                Drawer {
                    DrawerTrigger {
                        r#as: |slot: Slot| {
                            let mut attrs = slot.attributes;
                            attrs.push(Attribute::new("id", "open-default", None, false));
                            rsx! {
                                Button { attributes: attrs, {slot.children} }
                            }
                        },
                        "Open daily reflection"
                    }
                    DrawerContent {
                        DrawerHeader {
                            DrawerTitle { "A moment to reflect" }
                        }
                        DrawerDescription { "What was one useful thing you learned today?" }
                        p { style: "margin:0;line-height:1.5", "Give yourself a little room to notice." }
                        DrawerFooter {
                            DrawerClose {
                                r#as: |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new("id", "close-default", None, false));
                                    rsx! {
                                        Button { variant: ButtonVariant::Secondary, attributes: attrs, {slot.children} }
                                    }
                                },
                                "Done for now"
                            }
                        }
                    }
                }

                Drawer {
                    open: open_close_btn(),
                    on_open_change: move |value| open_close_btn.set(value),
                    DrawerTrigger {
                        id: "open-close-btn",
                        style: plain_trigger,
                        "With close button"
                    }
                    DrawerContent { show_close_button: true,
                        DrawerHeader {
                            DrawerTitle { "Quick check-in" }
                        }
                        DrawerDescription { "Mark today as complete or close this drawer." }
                        DrawerFooter {
                            DrawerClose {
                                r#as: |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new("id", "cancel-close-btn", None, false));
                                    rsx! {
                                        Button { variant: ButtonVariant::Ghost, attributes: attrs, {slot.children} }
                                    }
                                },
                                "Later"
                            }
                            Button {
                                id: "finish-btn",
                                variant: ButtonVariant::Secondary,
                                onclick: move |_| {
                                    saved.set(!saved());
                                    open_close_btn.set(false);
                                },
                                if saved() { "Undo check-in" } else { "Mark complete" }
                            }
                        }
                    }
                }
            }
            p { role: "status", style: "margin:0;line-height:1.5",
                if saved() { "Check-in saved." } else { "Not yet checked in." }
            }
        }
    }
}
