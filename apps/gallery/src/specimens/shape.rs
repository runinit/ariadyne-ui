use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut at = use_signal(|| 0usize);
    let name = SignatureShape::ALL[at() % SignatureShape::ALL.len()];
    rsx! {
        div { style: "display:flex;flex-wrap:wrap;gap:12px;font-size:40px;color:var(--v-olive);margin-bottom:16px",
            for name in ShapeName::ALL.iter().copied() {
                Shape { name }
            }
            Shape { style: "--c:var(--v-pink);font-size:64px" }
            Shape {
                name: ShapeName::Leaf,
                r#as: |slot: Slot| rsx! { b { ..slot.attributes, {slot.children} } },
            }
        }
        button { id: "next", onclick: move |_| at += 5, "next" }
        div { style: "display:flex;gap:16px;color:var(--v-blue)",
            div { style: "width:120px;height:120px", ShapeMorph { name } }
            div { style: "width:120px;height:120px",
                ShapeMorph { name, variant: ShapeMorphVariant::Outline, label: "Ideas taking shape" }
            }
        }
    }
}
