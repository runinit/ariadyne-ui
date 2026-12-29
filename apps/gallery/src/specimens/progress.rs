use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut value = use_signal(|| Some(38.0));
    let stack = "display:grid;gap:14px;width:300px;margin-bottom:16px";
    rsx! {
        div { style: "margin-bottom:12px",
            button { id: "advance", onclick: move |_| value.set(Some(78.0)), "Advance" }
        }
        div { style: stack,
            Progress { value, aria_label: "Organic" }
            Progress { value, size: ProgressSize::Sm, variant: ProgressVariant::Cream, aria_label: "Small cream" }
            Progress { value, size: ProgressSize::Lg, style: "--c:var(--v-pink)", aria_label: "Large" }
            Progress { value, appearance: ProgressAppearance::Line, style: "--c:var(--v-blue)", aria_label: "Line" }
            Progress { value, appearance: ProgressAppearance::Segmented, segments: 8, style: "--c:var(--v-olive)", aria_label: "Segmented" }
            Progress { aria_label: "Unavailable" }
            Progress { value: Some(65.0), aria_label: "Custom",
                ProgressIndicator { style: "--p:65%;--c:var(--v-pink)" }
            }
        }
        div { style: "display:flex;gap:16px;align-items:center;flex-wrap:wrap",
            Progress { value, appearance: ProgressAppearance::Orbit, size: ProgressSize::Sm, aria_label: "Orbit sm" }
            Progress { value, appearance: ProgressAppearance::Orbit, style: "--c:var(--v-blue)", aria_label: "Orbit" }
            Progress { appearance: ProgressAppearance::Orbit, aria_label: "Orbit unavailable" }
        }
    }
}
