use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

const STUDY_IMAGE: &str = "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20viewBox%3D%220%200%20800%20600%22%3E%3Crect%20width%3D%22800%22%20height%3D%22600%22%20fill%3D%22%23aec9d1%22%2F%3E%3Cpath%20d%3D%22M0%20470Q180%20150%20370%20380T800%20290V600H0%22%20fill%3D%22%23a7b974%22%2F%3E%3Ccircle%20cx%3D%22500%22%20cy%3D%22210%22%20r%3D%22154%22%20fill%3D%22%23edacc6%22%2F%3E%3Ccircle%20cx%3D%22140%22%20cy%3D%2290%22%20r%3D%2290%22%20fill%3D%22%23f1d58d%22%2F%3E%3Cpath%20d%3D%22M50%20500Q270%2030%20710%20480M30%20550Q330%2090%20750%20530%22%20fill%3D%22none%22%20stroke%3D%22%2325332d%22%20stroke-width%3D%223%22%2F%3E%3Cpath%20d%3D%22M500%20110v200M400%20210h200%22%20stroke%3D%22%2325332d%22%20stroke-width%3D%222%22%2F%3E%3C%2Fsvg%3E";

#[component]
pub fn Specimen() -> Element {
    let mut name = use_signal(|| "Room for good ideas".to_string());
    let mut draft = use_signal(|| "Room for good ideas".to_string());
    let mut kept = use_signal(|| false);
    let mut confirm_open = use_signal(|| false);
    let mut editor_open = use_signal(|| false);

    let row = "display:flex;flex-wrap:wrap;gap:12px;align-items:center";

    rsx! {
        div { style: "display:grid;gap:16px",
            div { class: "v-dialog-example__slip",
                span { class: "v-dialog-example__eyebrow", "One note. Three moments." }
                strong { "{name}" }
                p { style: "margin:0;line-height:1.6", "Confirm a choice, shape a draft or look a little closer." }
            }
            div { style: row,
                Dialog {
                    DialogTrigger {
                        r#as: |slot: Slot| {
                            let mut attrs = slot.attributes;
                            attrs.push(Attribute::new("id", "open-default", None, false));
                            rsx! {
                                Button { variant: ButtonVariant::Secondary, attributes: attrs, {slot.children} }
                            }
                        },
                        "Default"
                    }
                    DialogContent {
                        DialogHeader {
                            DialogTitle { "Quiet reminder" }
                        }
                        DialogDescription { "The unstyled layout keeps the original canvas card without an appearance surface." }
                        DialogFooter {
                            DialogClose {
                                r#as: |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new("id", "close-default", None, false));
                                    rsx! {
                                        Button { variant: ButtonVariant::Ghost, attributes: attrs, {slot.children} }
                                    }
                                },
                                "Close"
                            }
                        }
                    }
                }

                Dialog {
                    open: confirm_open(),
                    on_open_change: move |value| confirm_open.set(value),
                    DialogTrigger {
                        r#as: |slot: Slot| {
                            let mut attrs = slot.attributes;
                            attrs.push(Attribute::new("id", "open-confirmation", None, false));
                            rsx! {
                                Button { attributes: attrs, {slot.children} }
                            }
                        },
                        Icon { icon: icons::PLUS }
                        "Confirmation"
                    }
                    DialogContent { appearance: DialogAppearance::Confirmation, show_close_button: true,
                        DialogHeader {
                            span { class: "v-dialog__stamp", "aria-hidden": "true",
                                Icon { icon: icons::BOOKMARK }
                            }
                            DialogTitle { "Give this idea a home." }
                            DialogDescription { "Keep this note in the local sample collection. Nothing is sent anywhere." }
                        }
                        DialogBody { "aria-label": "Note detail",
                            p { style: "margin:0;line-height:1.7",
                                strong { "{name}" }
                                br {}
                                "An idea can start small. Keep it nearby until the next piece arrives."
                            }
                        }
                        DialogFooter {
                            DialogClose {
                                r#as: |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new("id", "cancel-confirmation", None, false));
                                    rsx! {
                                        Button { variant: ButtonVariant::Ghost, attributes: attrs, {slot.children} }
                                    }
                                },
                                "Cancel"
                            }
                            Button {
                                id: "keep-note",
                                onclick: move |_| {
                                    kept.set(!kept());
                                    confirm_open.set(false);
                                },
                                if kept() { "Remove from collection" } else { "Keep this note" }
                                Icon { icon: icons::BOOKMARK }
                            }
                        }
                    }
                }

                Dialog {
                    open: editor_open(),
                    on_open_change: move |value| {
                        editor_open.set(value);
                        if value {
                            draft.set(name());
                        }
                    },
                    DialogTrigger {
                        r#as: |slot: Slot| {
                            let mut attrs = slot.attributes;
                            attrs.push(Attribute::new("id", "open-editor", None, false));
                            rsx! {
                                Button { variant: ButtonVariant::Outline, attributes: attrs, {slot.children} }
                            }
                        },
                        Icon { icon: icons::PENCIL }
                        "Editor"
                    }
                    DialogContent { appearance: DialogAppearance::Editor, show_close_button: true,
                        DialogHeader {
                            span { class: "v-dialog__stamp", "aria-hidden": "true",
                                Icon { icon: icons::PENCIL }
                            }
                            DialogTitle { "A name worth keeping." }
                            DialogDescription { "A small change to this sample note. Cancel leaves the original intact." }
                        }
                        DialogBody { "aria-label": "Note editor",
                            form {
                                id: "dialog-note-form",
                                style: "display:grid;gap:12px;padding:12px",
                                onsubmit: move |event| {
                                    event.prevent_default();
                                    let trimmed = draft().trim().to_string();
                                    if !trimmed.is_empty() {
                                        name.set(trimmed);
                                        editor_open.set(false);
                                    }
                                },
                                Label { r#for: "dialog-note-name", "Note name" }
                                Input {
                                    id: "dialog-note-name",
                                    value: draft(),
                                    oninput: move |event: FormEvent| draft.set(event.value()),
                                    appearance: FieldAppearance::Editorial,
                                    autocomplete: "off",
                                    required: true,
                                    maxlength: 80,
                                }
                                small { "Up to 80 characters. Saved in this example only." }
                            }
                        }
                        DialogFooter {
                            DialogClose {
                                r#as: |slot: Slot| {
                                    let mut attrs = slot.attributes;
                                    attrs.push(Attribute::new("id", "cancel-editor", None, false));
                                    rsx! {
                                        Button { variant: ButtonVariant::Ghost, attributes: attrs, {slot.children} }
                                    }
                                },
                                "Cancel"
                            }
                            Button {
                                id: "save-note",
                                r#type: ButtonType::Submit,
                                form: "dialog-note-form",
                                disabled: draft().trim().is_empty(),
                                "Save name"
                                Icon { icon: icons::ARROW_RIGHT }
                            }
                        }
                    }
                }

                Dialog {
                    DialogTrigger {
                        r#as: |slot: Slot| {
                            let mut attrs = slot.attributes;
                            attrs.push(Attribute::new("id", "open-exhibit", None, false));
                            rsx! {
                                Button { variant: ButtonVariant::Outline, attributes: attrs, {slot.children} }
                            }
                        },
                        Icon { icon: icons::EYE }
                        "Exhibit"
                    }
                    DialogContent { appearance: DialogAppearance::Exhibit, show_close_button: true,
                        DialogHeader {
                            span { class: "v-dialog__stamp", "aria-hidden": "true",
                                Icon { icon: icons::EYE }
                            }
                            DialogTitle { "{name}" }
                            DialogDescription { "A field study in colour, contour and a little room to think." }
                        }
                        DialogBody { "aria-label": "Exhibit detail",
                            div { class: "v-dialog__exhibit",
                                img {
                                    src: STUDY_IMAGE,
                                    alt: "Pink sun, olive hills and two fine ink contours",
                                }
                                div {
                                    strong { "Collect. Connect. Continue." }
                                    p { style: "margin:0;line-height:1.7", "A simple composition with a clear centre of attention. The ink line carries your eye through it." }
                                    dl {
                                        dt { "Medium" }
                                        dd { "Locally authored SVG" }
                                        dt { "Collection" }
                                        dd { "Notebook studies ·01" }
                                    }
                                }
                            }
                        }
                        DialogFooter {
                            DialogClose {
                                r#as: |slot: Slot| rsx! {
                                    Button { variant: ButtonVariant::Ghost, attributes: slot.attributes, {slot.children} }
                                },
                                "Close"
                            }
                        }
                    }
                }
            }
            p { role: "status", style: "margin:0;line-height:1.6",
                if kept() { "Kept in this sample collection." } else { "Not yet kept." }
                " Current name: {name}."
            }
        }
    }
}
