use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:12px;margin-bottom:16px",
            div { style: "display:flex;gap:12px;align-items:center",
                Label { id: "lbl", r#for: "name", "Display name" }
                input { id: "name", r#type: "text" }
            }
            Label { size: LabelSize::Sm, r#for: "name", "Compact label" }
            Label {
                r#as: |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                "As span"
            }
        }
        Stats {
            Stat {
                span { "Latency" }
                b { "12" span { class: "u", "ms" } }
            }
            Stat { variant: StatVariant::Ul,
                span { "Requests" }
                b { "4,210" }
            }
            Stat { variant: StatVariant::Ul, class: "-dashed", style: "--wm:var(--v-pink)",
                span { "Target" }
                b { "99.9%" }
            }
        }
    }
}
