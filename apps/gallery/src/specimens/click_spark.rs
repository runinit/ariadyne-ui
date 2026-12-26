use ariadyne_ui::ui::{Button, ClickSpark};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut count = use_signal(|| 0usize);
    let current = count();
    let status = if current == 0 {
        "Click, tap, or focus the button and press Enter.".to_string()
    } else {
        let noun = if current == 1 { "mark" } else { "marks" };
        format!("{current} {noun} made in this demo.")
    };

    rsx! {
        div { style: "display: grid; width: 100%; gap: 16px",
            ClickSpark { height: 260.0, count: 10.0,
                Button { onclick: move |_| count += 1, "Make a small mark" }
            }
            p { role: "status", "{status}" }
        }
    }
}
