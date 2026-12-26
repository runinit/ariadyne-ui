use ariadyne_ui::{
    Slot,
    ui::{Meta, Title, *},
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            div { id: "type-hero-group", style: "display:grid;gap:6px;min-width:0",
                Caps { "Everyday type" }
                Hero { "Room to think." }
                Display {
                    "42"
                    span { class: "u", "notes" }
                }
            }
            Typography { id: "type-scale", style: "gap:8px",
                SectionTitle { "A considered collection" }
                Title { "Start with the useful details" }
                Lead { "Clear language gives ideas somewhere to land." }
                Body { "Body text keeps longer thoughts comfortable to read, with a steady rhythm." }
                BodySecondary { "Secondary text adds context without competing." }
                div { style: "display:flex;flex-wrap:wrap;align-items:baseline;gap:12px;min-width:0",
                    ControlText { "Save changes" }
                    Meta { "Updated 09:41" }
                    Value {
                        "128"
                        span { class: "u", "ms" }
                    }
                    Identifier { "note_7f3a" }
                }
            }
            Typography {
                id: "type-prose",
                r#as: move |slot: Slot| rsx! { article { ..slot.attributes, {slot.children} } },
                style: "gap:6px",
                h2 { "Prose rules" }
                p {
                    "Inline "
                    code { "code" }
                    " and an "
                    a { id: "prose-link", href: "#prose-link", "underlined link" }
                    " inside prose."
                }
                ul {
                    li { "First item keeps readable spacing." }
                }
                blockquote { "A quiet note set off by a pink rule." }
            }
        }
    }
}
