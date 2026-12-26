use ariadyne_ui::ui::{Button, ButtonVariant, TargetCursor};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut choice = use_signal(|| "Shapes");
    rsx! {
        div { style: "width:100%;display:grid;gap:16px",
            TargetCursor {
                div { style: "display:flex;gap:20px;flex-wrap:wrap;justify-content:center;padding-block:64px",
                    for label in ["Shapes", "Typography", "Motion"] {
                        Button {
                            key: "{label}",
                            variant: if choice() == label {
                                ButtonVariant::Accent
                            } else {
                                ButtonVariant::Secondary
                            },
                            aria_pressed: (choice() == label).to_string(),
                            onclick: move |_| choice.set(label),
                            "{label}"
                        }
                    }
                }
            }
            p { role: "status",
                "{choice()}"
                " selected. Hover or Tab between the buttons; press Enter to choose."
            }
        }
    }
}
