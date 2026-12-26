use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let pair = "display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:10px;margin-bottom:10px";
    let trio = "display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:10px;margin-bottom:10px";
    let input_style = "width:100%;height:32px;padding:0 12px;border:1px solid var(--v-edge);border-radius:var(--r-pill);background:var(--v-beige);color:var(--v-text);font-size:var(--fs-control)";
    let appearance_input =
        "width:100%;height:32px;border:0;color:var(--v-text);font-size:var(--fs-control)";
    let padded_appearance = "width:100%;height:32px;padding:0 12px;border:0;color:var(--v-text);font-size:var(--fs-control)";
    rsx! {
        div { style: pair,
            Field { control_id: "project",
                FieldLabel { id: "project-label", "Project" }
                FieldControl {
                    r#as: move |slot: Slot| rsx! {
                        input {
                            r#type: "text",
                            class: "v-input",
                            placeholder: "Cojeev",
                            style: input_style,
                            ..slot.attributes,
                        }
                    },
                }
                FieldDescription { "Short display name." }
            }
            Field { invalid: true, control_id: "slug",
                FieldLabel { "Slug" }
                FieldControl {
                    r#as: move |slot: Slot| rsx! {
                        input {
                            r#type: "text",
                            class: "v-input",
                            initial_value: "Cojeev!",
                            style: input_style,
                            ..slot.attributes,
                        }
                    },
                }
                FieldDescription { "Lowercase letters and dashes." }
                FieldError { "Already taken." }
            }
        }
        div { style: "display:grid;gap:10px;margin-bottom:10px",
            Field {
                layout: FieldLayout::Inline,
                appearance: FieldAppearance::Contour,
                control_id: "owner",
                FieldLabel { "Owner" }
                FieldControl {
                    r#as: move |slot: Slot| rsx! {
                        input {
                            r#type: "text",
                            class: "v-input",
                            placeholder: "Ada",
                            style: padded_appearance,
                            ..slot.attributes,
                        }
                    },
                }
                FieldDescription { "Primary contact." }
            }
            Field {
                layout: FieldLayout::Integrated,
                appearance: FieldAppearance::Inset,
                radius: ControlRadius::Soft,
                control_id: "note",
                FieldLabel { "Note" }
                FieldControl {
                    r#as: move |slot: Slot| rsx! {
                        input {
                            r#type: "text",
                            class: "v-input",
                            placeholder: "Release checklist",
                            style: appearance_input,
                            ..slot.attributes,
                        }
                    },
                }
                FieldDescription { "Visible to collaborators." }
            }
        }
        div { style: trio,
            Field { appearance: FieldAppearance::Contour, control_id: "app-contour",
                FieldLabel { "Contour" }
                FieldControl {
                    r#as: move |slot: Slot| rsx! {
                        input {
                            r#type: "text",
                            class: "v-input",
                            placeholder: "Contour",
                            style: padded_appearance,
                            ..slot.attributes,
                        }
                    },
                }
            }
            Field { appearance: FieldAppearance::Editorial, control_id: "app-editorial",
                FieldLabel { "Editorial" }
                FieldControl {
                    r#as: move |slot: Slot| rsx! {
                        input {
                            r#type: "text",
                            class: "v-input",
                            placeholder: "Editorial",
                            style: appearance_input,
                            ..slot.attributes,
                        }
                    },
                }
            }
            Field { appearance: FieldAppearance::Inset, control_id: "app-inset",
                FieldLabel { "Inset" }
                FieldControl {
                    r#as: move |slot: Slot| rsx! {
                        input {
                            r#type: "text",
                            class: "v-input",
                            placeholder: "Inset",
                            style: appearance_input,
                            ..slot.attributes,
                        }
                    },
                }
            }
        }
        FieldSet { id: "contact-set", style: "gap:10px",
            FieldLegend { "Contact" }
            FieldGroup { id: "contact-group", style: "grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:10px",
                Field { control_id: "email",
                    FieldLabel { "Email" }
                    FieldControl {
                        r#as: move |slot: Slot| rsx! {
                            input {
                                r#type: "email",
                                class: "v-input",
                                placeholder: "ada@example.com",
                                style: input_style,
                                ..slot.attributes,
                            }
                        },
                    }
                }
                Field { control_id: "handle",
                    FieldLabel { "Handle" }
                    FieldControl {
                        r#as: move |slot: Slot| rsx! {
                            input {
                                r#type: "text",
                                class: "v-input",
                                placeholder: "@ada",
                                style: input_style,
                                ..slot.attributes,
                            }
                        },
                    }
                }
            }
        }
    }
}
