use ariadyne_ui::ui::{AgentState, AgentStateSize, AgentStatus, Button, ButtonSize, ButtonVariant};
use dioxus::prelude::*;

fn demo_description(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "A little space for your next idea.",
        AgentStatus::Thinking => "Connecting the useful pieces.",
        AgentStatus::Working => "Taking the next step, with you in control.",
        AgentStatus::NeedsInput => "One choice before we continue.",
        AgentStatus::Complete => "Everything is ready to review.",
        AgentStatus::Error => "Something interrupted this step. You can try again.",
    }
}

fn button_label(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "Idle",
        AgentStatus::Thinking => "Thinking",
        AgentStatus::Working => "Working",
        AgentStatus::NeedsInput => "Your decision",
        AgentStatus::Complete => "Complete",
        AgentStatus::Error => "Error",
    }
}

#[component]
pub fn Specimen() -> Element {
    let mut status = use_signal(|| AgentStatus::Idle);
    let current = status();

    rsx! {
        div { style: "display:grid;gap:14px;width:100%;min-width:0",
            div { style: "display:grid;gap:10px;justify-items:center;min-width:0",
                AgentState {
                    id: "agent-state-hero",
                    status: current,
                    size: AgentStateSize::Lg,
                    description: demo_description(current),
                }
                div {
                    role: "group",
                    "aria-label": "Preview agent state",
                    style: "display:flex;flex-wrap:wrap;justify-content:center;gap:6px;min-width:0",
                    for &state in AgentStatus::ALL {
                        Button {
                            key: "{state.as_str()}",
                            id: "agent-btn-{state.as_str()}",
                            size: ButtonSize::Sm,
                            variant: if state == current { ButtonVariant::Default } else { ButtonVariant::Secondary },
                            "aria-pressed": if state == current { "true" } else { "false" },
                            onclick: move |_| status.set(state),
                            "{button_label(state)}"
                        }
                    }
                }
            }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:10px;min-width:0",
                for &state in AgentStatus::ALL {
                    AgentState {
                        key: "sm-{state.as_str()}",
                        id: "agent-sm-{state.as_str()}",
                        status: state,
                        size: AgentStateSize::Sm,
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:12px;min-width:0",
                AgentState {
                    id: "agent-md-custom",
                    status: AgentStatus::Complete,
                    size: AgentStateSize::Md,
                    label: "Draft ready",
                    description: "Two notes added for review.",
                }
            }
        }
    }
}
