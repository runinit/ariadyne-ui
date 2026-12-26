use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut large = use_signal(|| false);
    let controls = "display:flex;flex-wrap:wrap;gap:8px;margin-bottom:12px";
    let grid = "display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,300px),1fr));gap:12px";
    let weight_size = if large() {
        ReferenceTextSize::Lg
    } else {
        ReferenceTextSize::Default
    };

    rsx! {
        div { style: controls,
            button {
                id: "toggle-paused",
                r#type: "button",
                onclick: move |_| paused.set(!paused()),
                if paused() { "Resume" } else { "Pause" }
            }
            button {
                id: "toggle-size",
                r#type: "button",
                onclick: move |_| large.set(!large()),
                if large() { "Default size" } else { "Large size" }
            }
        }
        div { style: grid,
            VariableProximity {
                id: "vp-weight",
                text: "Closer feels different",
                variant: VariableProximityVariant::Weight,
                size: weight_size,
                paused: paused(),
            }
            VariableProximity {
                id: "vp-pressure",
                text: "Give ideas room",
                variant: VariableProximityVariant::Pressure,
                size: ReferenceTextSize::Sm,
                paused: paused(),
            }
            VariableProximity {
                id: "vp-paused",
                text: "A 👩\u{200D}🚀 thought",
                variant: VariableProximityVariant::Weight,
                size: ReferenceTextSize::Sm,
                paused: true,
                from_weight: 250.0,
                to_weight: 750.0,
                radius: 180.0,
            }
        }
    }
}
