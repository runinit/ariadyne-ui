use ariadyne_ui::ui::{Button, ButtonSize, CircuitBoard};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut replay = use_signal(|| 0_u64);
    rsx! {
        div { style: "display:grid;gap:var(--s-4);width:min(100%,42rem);min-width:0",
            CircuitBoard {
                label: "Release pipeline",
                inputs: vec!["Tests".to_string(), "Docs".to_string()],
                hub: "Release".to_string(),
                outputs: vec!["Registry".to_string(), "Preview".to_string()],
                replay_key: replay,
            }
            Button { size: ButtonSize::Lg, style: "justify-self:center", onclick: move |_| replay += 1, "Replay signal" }
            CircuitBoard {
                label: "Weather readings",
                inputs: vec!["Roof temperature".to_string(), "Garden moisture".to_string(), "Wind speed".to_string()],
                hub: "Weather station".to_string(),
                outputs: vec!["Home dashboard".to_string()],
            }
            CircuitBoard {
                label: "Scheduled delivery",
                inputs: Vec::<String>::new(),
                hub: "Nightly report".to_string(),
                outputs: vec!["Archive".to_string(), "Inbox".to_string()],
            }
        }
    }
}
