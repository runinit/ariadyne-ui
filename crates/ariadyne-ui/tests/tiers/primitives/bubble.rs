//! Server-rendered markup of the `Bubble` component family.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_all_seven_exports_with_upstream_tags_slots_and_parts() {
    let html = render(|| {
        rsx! {
            Bubble {
                BubbleRow {
                    BubbleContent { "Small steps leave room for good ideas." }
                    BubbleReaction {
                        aria_label: "Appreciate this thought",
                        aria_pressed: "false",
                        span { "aria-hidden": "true", "♥" }
                        span { "0" }
                    }
                }
                BubbleGap {}
                BubbleRow { variant: BubbleRowVariant::Me,
                    BubbleContent { variant: BubbleContentVariant::Me, "On it." }
                }
                BubbleTime { "09:41" }
                BubbleRow {
                    BubbleContent {
                        BubbleTyping {}
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div class="v-chat""#,
            r#"data-slot="bubble""#,
            r#"data-part="root""#,
            r#"<div class="v-chat__row""#,
            r#"data-slot="bubble-item""#,
            r#"data-part="item""#,
            r#"<div class="v-bubble""#,
            r#"data-slot="bubble-content""#,
            r#"data-part="content""#,
            r#"<div class="v-chat__gap""#,
            r#"data-slot="bubble-gap""#,
            r#"data-part="gap""#,
            r#"<div class="v-chat__row -me""#,
            r#"<div class="v-bubble -me""#,
            r#"<div class="v-chat__time""#,
            r#"data-slot="bubble-time""#,
            r#"data-part="time""#,
            r#"<button "#,
            r#"class="v-btn -secondary -sm v-bubble__reaction""#,
            r#"data-slot="bubble-reaction""#,
            r#"aria-label="Appreciate this thought""#,
            r#"aria-pressed="false""#,
            r#"<span "#,
            r#"class="v-bubble__typing""#,
            r#"data-slot="bubble-typing""#,
            r#"role="status""#,
            r#"aria-label="Typing""#,
            r#"class="v-bubble__typing-dot""#,
            r#"aria-hidden="true""#,
            r#"style="opacity:0.65;transform:none""#,
        ],
    );
    assert_eq!(html.matches(r#"class="v-bubble__typing-dot""#).count(), 3);
}

#[test]
fn bubble_content_supports_tail_variant_and_composable_me_tail_modifiers() {
    let html = render(|| {
        rsx! {
            Bubble {
                BubbleContent { id: "incoming-tail", variant: BubbleContentVariant::Tail, "Hello" }
                BubbleContent { id: "me-tail", variant: BubbleContentVariant::Me, class: "-tail", "Hi" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-bubble -tail""#,
            r#"id="incoming-tail""#,
            r#"class="v-bubble -me -tail""#,
            r#"id="me-tail""#,
        ],
    );
}

#[test]
fn bubble_typing_supports_custom_label_and_attribute_overrides() {
    let html = render(|| {
        rsx! {
            BubbleTyping {
                label: "Assistant is typing",
                id: "typing-1",
                class: "extra-typing",
                style: "padding-left:8px",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-bubble__typing extra-typing""#,
            r#"id="typing-1""#,
            r#"aria-label="Assistant is typing""#,
            r#"role="status""#,
            r#"style="padding-left:8px""#,
        ],
    );
}

#[test]
fn bubble_reaction_forwards_button_props_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            BubbleReaction {
                aria_label: "Remove appreciation",
                aria_pressed: "true",
                disabled: true,
                variant: ButtonVariant::Accent,
                size: ButtonSize::Default,
                id: "react-1",
                class: "extra-react",
                style: "min-width:44px",
                "1"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-btn -accent v-bubble__reaction extra-react""#,
            r#"data-slot="bubble-reaction""#,
            r#"data-state="disabled""#,
            r#"aria-disabled="true""#,
            r#"aria-label="Remove appreciation""#,
            r#"aria-pressed="true""#,
            r#"id="react-1""#,
            r#"style="min-width:44px""#,
        ],
    );
}

#[test]
fn merges_caller_attributes_and_as_overrides() {
    let html = render(|| {
        rsx! {
            Bubble {
                id: "chat-root",
                class: "custom-chat",
                aria_label: "Conversation",
                style: "--bubble-surface:var(--v-canvas)",
                r#as: move |slot: Slot| rsx! { section { ..slot.attributes, {slot.children} } },
                BubbleRow {
                    r#as: move |slot: Slot| rsx! { article { ..slot.attributes, {slot.children} } },
                    BubbleContent {
                        "data-slot": "custom-bubble",
                        r#as: move |slot: Slot| rsx! { p { ..slot.attributes, {slot.children} } },
                        "Message body"
                    }
                }
                BubbleGap {
                    r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                }
                BubbleTime {
                    r#as: move |slot: Slot| rsx! { time { ..slot.attributes, {slot.children} } },
                    "10:04"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<section "#,
            r#"class="v-chat custom-chat""#,
            r#"id="chat-root""#,
            r#"data-slot="bubble""#,
            r#"data-part="root""#,
            r#"aria-label="Conversation""#,
            r#"style="--bubble-surface:var(--v-canvas)""#,
            r#"<article class="v-chat__row""#,
            r#"data-slot="bubble-item""#,
            r#"<p class="v-bubble""#,
            r#"data-slot="custom-bubble""#,
            r#"data-part="content""#,
            r#"<span class="v-chat__gap""#,
            r#"data-slot="bubble-gap""#,
            r#"<time class="v-chat__time""#,
            r#"data-slot="bubble-time""#,
            "10:04",
        ],
    );
}

#[test]
fn plain_avatar_class_inside_bubble_row_does_not_match_avatar_base_rule() {
    let html = render(|| {
        rsx! {
            Bubble {
                BubbleRow {
                    div { class: "v-avatar", "SJ" }
                    Avatar { AvatarFallback { "MS" } }
                    BubbleContent { "Hello" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div class="v-avatar">SJ</div>"#,
            r#"<span class="v-avatar" data-part="root" data-slot="avatar""#,
            r#"<div class="v-bubble" data-part="content" data-slot="bubble-content""#,
        ],
    );
}
