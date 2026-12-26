use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const SCROLL_TEXT: &str = "Line 01 — Quiet margin notes\nLine 02 — Keep the draft moving\nLine 03 — Short paragraphs breathe\nLine 04 — Measure before trimming\nLine 05 — Let headings carry weight\nLine 06 — Save the rough sketches\nLine 07 — Review spacing at rest\nLine 08 — Check focus visibility\nLine 09 — Preserve native editing\nLine 10 — Scrollbars track edits\nLine 11 — Resize from lower edge\nLine 12 — Keyboard navigation works\nLine 13 — Respect reduced motion\nLine 14 — Keep light and dark clear\nLine 15 — Verify narrow viewports\nLine 16 — Final line in the buffer";

#[component]
pub fn Specimen() -> Element {
    let mut draft = use_signal(|| "A short draft ready to share.".to_string());
    let stack = "display:grid;gap:12px;max-width:480px";
    rsx! {
        div { style: stack,
            Textarea {
                id: "default-note",
                placeholder: "Write a thought…",
            }
            Textarea {
                id: "contour-note",
                appearance: FieldAppearance::Contour,
                radius: ControlRadius::Soft,
                style: "min-height:64px;height:64px",
                "Contour surface"
            }
            Textarea {
                id: "editorial-note",
                appearance: FieldAppearance::Editorial,
                style: "min-height:64px;height:64px",
                "Editorial surface"
            }
            Textarea {
                id: "inset-note",
                appearance: FieldAppearance::Inset,
                style: "min-height:64px;height:64px",
                "Inset surface"
            }
            Textarea {
                id: "disabled-note",
                disabled: true,
                style: "min-height:56px;height:56px",
                "Read-only draft"
            }
            TextareaScrollArea {
                id: "scroll-wrap",
                Textarea {
                    id: "scroll-note",
                    style: "min-height:112px;height:112px",
                    "{SCROLL_TEXT}"
                }
            }
            TextareaComposer {
                id: "composer-shell",
                Textarea {
                    id: "composer-note",
                    name: "draft",
                    rows: 3,
                    maxlength: 240,
                    style: "min-height:76px;height:76px",
                    value: draft(),
                    oninput: move |e: FormEvent| draft.set(e.value()),
                }
                TextareaComposerBar {
                    style: "justify-content:space-between",
                    TextareaCount {
                        id: "composer-count",
                        value: draft(),
                        max_length: 240,
                    }
                    Button {
                        size: ButtonSize::Sm,
                        "Send"
                    }
                }
            }
        }
    }
}
