use ariadyne_ui::ui::{AnnotatedText, AnnotatedTextVariant};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:var(--s-3);line-height:1.8;min-width:0",
            p {
                "Meet at the "
                AnnotatedText { id: "annotated-text-underline", "north gate" }
                " by "
                AnnotatedText { id: "annotated-text-circle", variant: AnnotatedTextVariant::Circle, "sunset" }
                "."
            }
            p {
                "Bring "
                AnnotatedText { id: "annotated-text-brackets", variant: AnnotatedTextVariant::Brackets, "a pencil" }
                " and a sketchbook."
            }
            p { style: "max-width:23ch",
                AnnotatedText { id: "annotated-text-multiline",
                    "Sketch the shadows before the last light fades."
                }
            }
        }
    }
}
