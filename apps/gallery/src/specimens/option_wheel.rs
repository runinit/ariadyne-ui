use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn sample_items() -> Vec<OptionWheelItem> {
    vec![
        OptionWheelItem {
            id: "begin".to_string(),
            label: "Begin".to_string(),
            description: Some("Every useful thing begins with a little room to explore.".to_string()),
        },
        OptionWheelItem {
            id: "gather".to_string(),
            label: "Gather".to_string(),
            description: Some("Bring the pieces together and find the next useful step.".to_string()),
        },
        OptionWheelItem {
            id: "remember".to_string(),
            label: "Remember".to_string(),
            description: Some("Keep the things that matter close enough to return to.".to_string()),
        },
        OptionWheelItem {
            id: "grow".to_string(),
            label: "Grow".to_string(),
            description: Some("Let a small idea become a dependable daily practice.".to_string()),
        },
        OptionWheelItem {
            id: "connect".to_string(),
            label: "Connect".to_string(),
            description: Some("Give related thoughts a place to meet.".to_string()),
        },
        OptionWheelItem {
            id: "return".to_string(),
            label: "Return".to_string(),
            description: Some("Pick up the thread exactly where you left it.".to_string()),
        },
    ]
}

#[component]
pub fn Specimen() -> Element {
    let mut presentation = use_signal(|| OptionWheelPresentation::Arc);
    let mut side = use_signal(|| OptionWheelSide::Left);
    let mut empty = use_signal(|| false);
    let mut selected = use_signal(|| 0isize);

    let items = use_memo(move || {
        if empty() {
            Vec::new()
        } else {
            sample_items()
        }
    });

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            div { style: "display:flex;flex-wrap:wrap;gap:8px;justify-content:center",
                Button {
                    id: "pres-arc",
                    size: ButtonSize::Sm,
                    variant: if presentation() == OptionWheelPresentation::Arc {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(OptionWheelPresentation::Arc),
                    "Arc"
                }
                Button {
                    id: "pres-reel",
                    size: ButtonSize::Sm,
                    variant: if presentation() == OptionWheelPresentation::Reel {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(OptionWheelPresentation::Reel),
                    "Reel"
                }
                Button {
                    id: "pres-compact",
                    size: ButtonSize::Sm,
                    variant: if presentation() == OptionWheelPresentation::Compact {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(OptionWheelPresentation::Compact),
                    "Compact"
                }
                Button {
                    id: "side-right",
                    size: ButtonSize::Sm,
                    variant: if side() == OptionWheelSide::Right {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| {
                        let next = if side() == OptionWheelSide::Right {
                            OptionWheelSide::Left
                        } else {
                            OptionWheelSide::Right
                        };
                        side.set(next);
                    },
                    "Right side"
                }
                Button {
                    id: "toggle-empty",
                    size: ButtonSize::Sm,
                    variant: if empty() {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| empty.toggle(),
                    "Empty"
                }
            }
            OptionWheel {
                id: "wheel",
                items,
                presentation: presentation(),
                side: side(),
                selected_index: Some(selected()),
                on_selection_change: move |next| selected.set(next as isize),
            }
        }
    }
}
