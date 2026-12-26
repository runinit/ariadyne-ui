use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut explored = use_signal(|| false);
    rsx! {
        div { style: "display:grid;justify-items:center;gap:48px;padding:48px 16px;width:100%;min-width:0",
            FloatLayer { id: "float-drift", depth: 80.0, drift: 9.0,
                Card { variant: CardVariant::Pink, CardTitle { "Idle drift" } }
            }
            FloatLayer { id: "float-scroll", depth: -80.0, drift: 0.0, replay: true,
                delay: 0.1, reveal_duration: 0.6, reveal_distance: 40.0,
                Card { variant: CardVariant::Blue, CardTitle { "Reverse scroll" } }
            }
            FloatLayer {
                id: "float-control", depth: 0.0, drift: 0.0,
                style: "transform:rotate(3deg);min-height:44px;padding:8px 20px",
                aria_pressed: explored().to_string(),
                r#as: move |slot: Slot| rsx! { button { r#type: "button", onclick: move |_| explored.toggle(), ..slot.attributes, {slot.children} } },
                if explored() { "Explored" } else { "Explore" }
            }
        }
    }
}
