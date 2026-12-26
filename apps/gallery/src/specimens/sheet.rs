use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut checked = use_signal(|| true);
    let row = "display:flex;flex-wrap:wrap;gap:12px;align-items:center";
    let switch_row = "display:flex;align-items:center;justify-content:space-between;gap:16px";
    let plain_trigger = "padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer";

    rsx! {
        div { style: "display:grid;gap:16px",
            div { style: row,
                Sheet {
                    SheetTrigger {
                        r#as: |slot: Slot| {
                            let mut attrs = slot.attributes;
                            attrs.push(Attribute::new("id", "open-end", None, false));
                            rsx! {
                                Button { attributes: attrs, {slot.children} }
                            }
                        },
                        "Workspace preferences"
                    }
                    SheetContent {
                        SheetHeader {
                            SheetTitle { "Make yourself at home" }
                        }
                        SheetDescription { "A few preferences for this example workspace." }
                        div { style: switch_row,
                            span { "Daily reflection" }
                            Switch {
                                id: "sheet-switch",
                                checked: checked(),
                                on_checked_change: move |value| checked.set(value),
                                "aria-label": "Daily reflection",
                            }
                        }
                        p { style: "margin:0;color:var(--v-text-2);font-size:var(--fs-meta)",
                            if checked() {
                                "A daily reflection is enabled."
                            } else {
                                "Daily reflections are off."
                            }
                        }
                        SheetFooter {
                            SheetClose {
                                r#as: |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new("id", "done-end", None, false));
                                    rsx! {
                                        Button { attributes: attrs, {slot.children} }
                                    }
                                },
                                "Done"
                            }
                        }
                    }
                }

                Sheet {
                    SheetTrigger {
                        id: "open-plain-end",
                        style: plain_trigger,
                        "End (plain)"
                    }
                    SheetContent {
                        SheetHeader {
                            SheetTitle { "End surface" }
                        }
                        SheetDescription { "Opened from a plain trigger to isolate slide-inline motion." }
                        SheetFooter {
                            SheetClose {
                                r#as: |slot: Slot| rsx! {
                                    Button { variant: ButtonVariant::Ghost, attributes: slot.attributes, {slot.children} }
                                },
                                "Close"
                            }
                        }
                    }
                }

                Sheet {
                    SheetTrigger {
                        id: "open-start",
                        style: plain_trigger,
                        "Start side"
                    }
                    SheetContent { side: SheetSide::Start, show_close_button: true,
                        SheetHeader {
                            SheetTitle { "Quick notes" }
                        }
                        SheetDescription { "Anchored to the inline start edge with a close button." }
                        p { style: "margin:0;line-height:1.6",
                            "In left-to-right reading order, this sheet enters from the left edge."
                        }
                        SheetFooter {
                            SheetClose {
                                r#as: |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new("id", "done-start", None, false));
                                    rsx! {
                                        Button { variant: ButtonVariant::Ghost, attributes: attrs, {slot.children} }
                                    }
                                },
                                "Close"
                            }
                        }
                    }
                }

                DirectionProvider { dir: TextDirection::Rtl,
                    Sheet {
                        SheetTrigger {
                            r#as: |slot: Slot| {
                                let mut attrs = slot.attributes;
                                attrs.push(Attribute::new("id", "open-rtl-start", None, false));
                                rsx! {
                                    Button { variant: ButtonVariant::Outline, attributes: attrs, {slot.children} }
                                }
                            },
                            "RTL start"
                        }
                        SheetContent { side: SheetSide::Start, show_close_button: true,
                            SheetHeader {
                                SheetTitle { "ملاحظات سريعة" }
                            }
                            SheetDescription { "تفتح هذه اللوحة من حافة البداية في اتجاه اليمين إلى اليسار." }
                            SheetFooter {
                                SheetClose {
                                    r#as: |slot: Slot| rsx! {
                                        Button { variant: ButtonVariant::Ghost, attributes: slot.attributes, {slot.children} }
                                    },
                                    "إغلاق"
                                }
                            }
                        }
                    }

                    Sheet {
                        SheetTrigger {
                            r#as: |slot: Slot| {
                                let mut attrs = slot.attributes;
                                attrs.push(Attribute::new("id", "open-rtl-override", None, false));
                                rsx! {
                                    Button { variant: ButtonVariant::Outline, attributes: attrs, {slot.children} }
                                }
                            },
                            "Explicit LTR"
                        }
                        SheetContent {
                            side: SheetSide::End,
                            dir: TextDirection::Ltr,
                            SheetHeader {
                                SheetTitle { "Explicit direction" }
                            }
                            SheetDescription { "Explicit dir overrides the surrounding RTL DirectionProvider." }
                            SheetFooter {
                                SheetClose {
                                    r#as: |slot: Slot| rsx! {
                                        Button { variant: ButtonVariant::Ghost, attributes: slot.attributes, {slot.children} }
                                    },
                                    "Done"
                                }
                            }
                        }
                    }
                }
            }
            p { role: "status", style: "margin:0;line-height:1.6",
                if checked() {
                    "Daily reflection: on."
                } else {
                    "Daily reflection: off."
                }
            }
        }
    }
}
