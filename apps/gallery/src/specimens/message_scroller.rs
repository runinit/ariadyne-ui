use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const BUBBLE_IN: &str = "padding:10px 14px;background:var(--card);font-size:var(--fs-control);line-height:1.45;color:var(--v-text)";
const BUBBLE_ME: &str = "padding:10px 14px;background:var(--v-pink-soft);font-size:var(--fs-control);line-height:1.45;color:var(--v-text)";
const STATUS_STYLE: &str = "font-size:var(--fs-meta);color:var(--muted-foreground)";

#[component]
pub fn Specimen() -> Element {
    let mut messages = use_signal(|| {
        vec![
            "A place to gather ideas.".to_string(),
            "Follow the thread that feels useful.".to_string(),
            "Small steps are still steps.".to_string(),
            "Keep the context close at hand.".to_string(),
            "Let’s make a little room to think.".to_string(),
        ]
    });
    let mut at_bottom = use_signal(|| true);

    rsx! {
        div { style: "display:grid;gap:14px;width:100%;max-width:560px;min-width:0",
            MessageScroller {
                id: "ms-primary",
                aria_label: "Conversation thread",
                style: "height:260px",
                on_at_bottom_change: move |bottom| at_bottom.set(bottom),
                for (i, message) in messages().into_iter().enumerate() {
                    Message {
                        key: "{i}",
                        variant: if i % 2 == 1 { MessageVariant::Me } else { MessageVariant::Default },
                        MessageContent {
                            div {
                                class: "v-bubble",
                                style: if i % 2 == 1 { BUBBLE_ME } else { BUBBLE_IN },
                                "{message}"
                            }
                            MessageDescription {
                                if i % 2 == 1 {
                                    "You · note {i + 1}"
                                } else {
                                    "Cojeev · note {i + 1}"
                                }
                            }
                        }
                    }
                }
                MessageScrollerJump { id: "ms-jump" }
            }
            div { style: "display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px",
                Button {
                    id: "ms-add",
                    onclick: move |_| {
                        let next = messages.len() + 1;
                        messages.write().push(format!("New thought {next}: keep what matters."));
                    },
                    "Add a message"
                }
                span { id: "ms-status", style: STATUS_STYLE,
                    if at_bottom() {
                        "Following latest"
                    } else {
                        "Paused — scrolled up"
                    }
                }
            }
            MessageScroller {
                id: "ms-auto",
                aria_label: "Short notes",
                scrollbar_type: ScrollAreaType::Auto,
                style: "height:124px",
                Message {
                    MessageContent {
                        div { class: "v-bubble", style: BUBBLE_IN, "Auto rail stays quiet when notes fit." }
                        MessageDescription { "Cojeev · auto scrollbar" }
                    }
                }
                MessageScrollerJump { id: "ms-auto-jump", "Latest" }
            }
        }
    }
}
