use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let stack = "display:grid;gap:12px;max-width:640px";
    rsx! {
        div { style: stack,
            Collapsible {
                CollapsibleTrigger { id: "default-trigger", "Default closed" }
                CollapsibleContent { "Short detail kept tucked away until expanded." }
            }
            Collapsible { default_open: true,
                CollapsibleTrigger { id: "open-trigger", "Default open" }
                CollapsibleContent { "Visible from the first render." }
            }
            Collapsible { disabled: true,
                CollapsibleTrigger { id: "disabled-trigger", "Disabled trigger" }
                CollapsibleContent { "Should stay hidden." }
            }
            Collapsible { appearance: CollapsibleAppearance::Inline,
                CollapsibleTrigger { id: "inline-trigger", "Inline detail" }
                CollapsibleContent {
                    p { "A quiet section framed by top and bottom hairlines." }
                }
            }
            Collapsible { appearance: CollapsibleAppearance::Checklist,
                CollapsibleTrigger { id: "checklist-trigger",
                    span { class: "v-collapsible__summary",
                        span { "Before you share" }
                        small { "A short preparation list" }
                    }
                }
                CollapsibleContent {
                    ol { class: "v-collapsible__checklist",
                        li { span { "aria-hidden": "true", "01" } "Give the work a clear title" }
                        li { span { "aria-hidden": "true", "02" } "Leave one next step" }
                    }
                }
            }
            Collapsible { appearance: CollapsibleAppearance::Inspector,
                CollapsibleTrigger { id: "inspector-trigger",
                    span { class: "v-collapsible__summary",
                        span { "Behind this file" }
                        small { "Labelled metadata" }
                    }
                }
                CollapsibleContent {
                    dl { class: "v-collapsible__inspector",
                        div {
                            dt { "Document" }
                            dd { "Field notes.md" }
                        }
                        div {
                            dt { "Format" }
                            dd { "Plain Markdown" }
                        }
                    }
                }
            }
            Collapsible {
                CollapsibleTrigger {
                    r#as: move |slot: Slot| rsx! {
                        button {
                            id: "as-child-trigger",
                            r#type: "button",
                            ..slot.attributes,
                            "Custom asChild button"
                        }
                    },
                    "Ignored"
                }
                CollapsibleContent { "Rendered without an extra indicator sibling." }
            }
        }
    }
}
