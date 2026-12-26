use ariadyne_ui::ui::{Meta, focus_session::FocusSession, *};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut minutes = use_signal(|| "5".to_owned());
    let mut receipt = use_signal(|| "Choose a duration, then begin when you are ready.".to_owned());

    let selected_minutes = minutes();
    let duration_seconds = selected_minutes.parse::<f64>().unwrap_or(5.0) * 60.0;
    let receipt_text = receipt();

    rsx! {
        div { style: "display:grid;gap:20px;width:100%;max-width:440px;margin-inline:auto;min-width:0",
            ToggleGroup {
                id: "focus-duration",
                mode: ToggleGroupMode::Single,
                value: Some(selected_minutes.clone()),
                aria_label: "Session duration",
                style: "justify-content:center",
                on_value_change: move |value: String| {
                    if value.is_empty() {
                        return;
                    }
                    receipt.set(format!("A fresh {value}-minute session is ready."));
                    minutes.set(value);
                },
                ToggleGroupItem {
                    id: "dur-5",
                    value: "5",
                    aria_label: "5 minutes",
                    "5 min"
                }
                ToggleGroupItem {
                    id: "dur-15",
                    value: "15",
                    aria_label: "15 minutes",
                    "15 min"
                }
                ToggleGroupItem {
                    id: "dur-25",
                    value: "25",
                    aria_label: "25 minutes",
                    "25 min"
                }
            }
            FocusSession {
                key: "{selected_minutes}",
                name: "Make room for one good idea",
                description: "One task. A little uninterrupted time.",
                duration_seconds,
                on_action: move |event: OrganismAction| {
                    let message = match event.action {
                        OrganismActionKind::Start => "Your local focus session has started.".to_owned(),
                        OrganismActionKind::Pause => "Paused. Your remaining time is kept here.".to_owned(),
                        OrganismActionKind::Reset => "A fresh session is ready.".to_owned(),
                        OrganismActionKind::Complete => "Session complete. Take a little break.".to_owned(),
                        other => format!("Local session action: {other:?}."),
                    };
                    receipt.set(message);
                },
            }
            Meta { "data-example-receipt": "focus-session", "{receipt_text}" }
        }
    }
}
