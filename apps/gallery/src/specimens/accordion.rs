use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let stack = "display:grid;gap:8px;max-width:640px";
    rsx! {
        div { style: stack,
            Accordion {
                id: "acc-default",
                collapsible: true,
                default_value: "one",
                AccordionItem { id: "acc-default-one", value: "one",
                    AccordionTrigger {
                        Icon { icon: icons::BOOK_OPEN, feedback: false }
                        "Painted card"
                    }
                    AccordionContent { "Default open card with watermark." }
                }
                AccordionItem { id: "acc-default-two", value: "two",
                    AccordionTrigger { "Second card" }
                    AccordionContent { "Yellow accent when opened." }
                }
                AccordionItem { id: "acc-default-disabled", value: "three", disabled: true,
                    AccordionTrigger { "Disabled card" }
                    AccordionContent { "Should stay closed." }
                }
            }
            Accordion {
                id: "acc-faq",
                appearance: AccordionAppearance::Faq,
                collapsible: true,
                AccordionItem { id: "acc-faq-one", value: "f1",
                    AccordionTrigger {
                        span { class: "v-acc__summary",
                            span { "Quick answer" }
                        }
                    }
                    AccordionContent {
                        div { class: "v-acc__detail",
                            p { "Plus becomes a minus." }
                        }
                    }
                }
                AccordionItem { id: "acc-faq-two", value: "f2",
                    AccordionTrigger {
                        span { class: "v-acc__summary",
                            span { "Second question" }
                        }
                    }
                    AccordionContent {
                        div { class: "v-acc__detail",
                            p { "Rest carries an accent tint." }
                        }
                    }
                }
            }
            Accordion {
                id: "acc-chapters",
                appearance: AccordionAppearance::Chapters,
                collapsible: true,
                AccordionItem { id: "acc-chapters-one", value: "c1",
                    AccordionTrigger {
                        span { class: "v-acc__index", "aria-hidden": "true", "01" }
                        span { class: "v-acc__summary",
                            span { "First step" }
                            small { "Numbered guide" }
                        }
                    }
                    AccordionContent {
                        div { class: "v-acc__detail",
                            span { class: "v-acc__eyebrow", "01 / Guide" }
                            p { "Aligned along the dashed spine." }
                        }
                    }
                }
            }
            Accordion {
                id: "acc-editorial",
                appearance: AccordionAppearance::Editorial,
                collapsible: true,
                AccordionItem { id: "acc-editorial-one", value: "e1",
                    AccordionTrigger {
                        span { class: "v-acc__index", "aria-hidden": "true", "01" }
                        span { class: "v-acc__summary",
                            span { "Preview card" }
                            small { "Motif inside" }
                        }
                    }
                    AccordionContent {
                        div { class: "v-acc__preview", "aria-hidden": "true",
                            ShapeMorph {
                                class: "v-acc__preview-echo",
                                name: SignatureShape::CloverSoft,
                                variant: ShapeMorphVariant::Outline,
                            }
                            ShapeMorph {
                                class: "v-acc__preview-shape",
                                name: SignatureShape::Cushion,
                            }
                            span { class: "v-acc__preview-letter", "Aa" }
                        }
                        div { class: "v-acc__detail",
                            span { class: "v-acc__eyebrow", "01 / Ownership" }
                            p { "Supporting motif beside copy." }
                        }
                    }
                }
            }
            Accordion {
                id: "acc-multi",
                mode: AccordionMode::Multiple,
                AccordionItem { id: "acc-multi-one", value: "m1",
                    AccordionTrigger { "Multiple first" }
                    AccordionContent { "First open panel." }
                }
                AccordionItem { id: "acc-multi-two", value: "m2",
                    AccordionTrigger {
                        r#as: move |slot: Slot| rsx! {
                            button { r#type: "button", ..slot.attributes, "Custom trigger" }
                        },
                        "Ignored"
                    }
                    AccordionContent { "Rendered without default indicator." }
                }
            }
        }
    }
}
