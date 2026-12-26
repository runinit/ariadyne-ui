use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut reacted = use_signal(|| false);
    let mut typing = use_signal(|| true);

    rsx! {
        div { style: "display:grid;gap:16px;width:100%;max-width:560px;min-width:0",
            Bubble { id: "bubble-thread",
                BubbleRow {
                    div { class: "v-avatar", style: "border-radius:999px;background:var(--v-pink-soft);color:var(--v-text);display:grid;place-items:center", "SJ" }
                    BubbleContent { "Small steps leave room for good ideas." }
                }
                BubbleRow {
                    div { style: "display:grid;min-width:0;gap:4px",
                        BubbleContent { variant: BubbleContentVariant::Tail, "long-reference-token-0123456789-abcdefghijklmnopqrstuvwxyz" }
                        BubbleReaction {
                            id: "bubble-reaction",
                            aria_label: if reacted() { "Remove appreciation" } else { "Appreciate this thought" },
                            aria_pressed: if reacted() { "true" } else { "false" },
                            onclick: move |_| reacted.toggle(),
                            span { "aria-hidden": "true", "♥" }
                            span { if reacted() { "1" } else { "0" } }
                        }
                    }
                }
                BubbleTime { "09:41" }
                BubbleGap {}
                BubbleRow { variant: BubbleRowVariant::Me,
                    BubbleContent { variant: BubbleContentVariant::Me, class: "-tail", "Let’s keep the layout quiet and clear." }
                }
                BubbleTime {
                    r#as: move |slot: Slot| rsx! { time { ..slot.attributes, {slot.children} } },
                    "09:42"
                }
                MotionPresence { present: typing,
                    MotionSurface { preset: PresencePreset::Rise,
                        BubbleRow {
                            BubbleContent {
                                BubbleTyping { id: "bubble-typing", label: "Typing preview" }
                            }
                        }
                    }
                }
            }
            Button {
                id: "typing-toggle",
                variant: ButtonVariant::Secondary,
                aria_pressed: if typing() { "true" } else { "false" },
                style: "justify-self:start",
                onclick: move |_| typing.toggle(),
                if typing() { "Hide typing preview" } else { "Show typing preview" }
            }
        }
    }
}
