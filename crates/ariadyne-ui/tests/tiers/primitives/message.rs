//! Server-rendered markup of `Message`, `MessageContent`, and `MessageDescription`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_all_three_exports_with_upstream_tags_slots_and_parts() {
    let html = render(|| {
        rsx! {
            Message {
                MessageContent {
                    p { "I have grouped your notes into three themes." }
                    MessageDescription { "Cojeev · 09:41" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div class="v-msg""#,
            r#"data-slot="message""#,
            r#"data-part="root""#,
            r#"<div class="v-msg__stack""#,
            r#"data-slot="message-content""#,
            r#"data-part="content""#,
            r#"<p class="v-prov""#,
            r#"data-slot="message-description""#,
            r#"data-part="description""#,
            "I have grouped your notes into three themes.",
            "Cojeev · 09:41",
        ],
    );
}

#[test]
fn message_variants_apply_modifier_class() {
    let html = render(|| {
        rsx! {
            Message { id: "incoming", variant: MessageVariant::Default, "hi" }
            Message { id: "outgoing", variant: MessageVariant::Me, "hello" }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-msg""#,
            r#"id="incoming""#,
            r#"class="v-msg -me""#,
            r#"id="outgoing""#,
        ],
    );
}

#[test]
fn merges_caller_attributes_and_styles() {
    let html = render(|| {
        rsx! {
            Message {
                variant: MessageVariant::Me,
                class: "extra-msg",
                id: "msg-1",
                "data-slot": "custom-msg",
                aria_label: "Sent message",
                style: "max-width:480px",
                MessageContent {
                    class: "extra-stack",
                    role: "group",
                    style: "gap:10px",
                    MessageDescription {
                        class: "extra-desc",
                        id: "msg-meta",
                        "You · 09:42"
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-msg -me extra-msg""#,
            r#"id="msg-1""#,
            r#"data-slot="custom-msg""#,
            r#"data-part="root""#,
            r#"aria-label="Sent message""#,
            r#"style="max-width:480px""#,
            r#"class="v-msg__stack extra-stack""#,
            r#"role="group""#,
            r#"style="gap:10px""#,
            r#"class="v-prov extra-desc""#,
            r#"id="msg-meta""#,
        ],
    );
}

#[test]
fn as_override_renders_requested_elements_with_merged_attributes() {
    let html = render(|| {
        rsx! {
            Message {
                variant: MessageVariant::Default,
                r#as: move |slot: Slot| rsx! { article { ..slot.attributes, {slot.children} } },
                MessageContent {
                    r#as: move |slot: Slot| rsx! { section { ..slot.attributes, {slot.children} } },
                    MessageDescription {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        "Archive · 09:45"
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<article class="v-msg""#,
            r#"data-slot="message""#,
            r#"data-part="root""#,
            r#"<section class="v-msg__stack""#,
            r#"data-slot="message-content""#,
            r#"data-part="content""#,
            r#"<span class="v-prov""#,
            r#"data-slot="message-description""#,
            r#"data-part="description""#,
            "Archive · 09:45",
        ],
    );
}

#[test]
fn plain_bubble_class_inside_message_does_not_match_bubble_content_base_rule() {
    let html = render(|| {
        rsx! {
            Message {
                MessageContent {
                    div { class: "v-bubble", "Plain caller bubble" }
                    BubbleContent { "Component bubble" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div class="v-bubble">Plain caller bubble</div>"#,
            r#"<div class="v-bubble" data-part="content" data-slot="bubble-content""#,
        ],
    );
    let css = include_str!("../../../assets/ariadyne.css");
    assert!(
        css.contains(r#".v-bubble:where([data-slot="bubble-content"]) {"#),
        "expected scoped BubbleContent base selector"
    );
    assert!(
        !css.contains("\n.v-bubble {"),
        "unexpected unscoped .v-bubble base rule in bundle"
    );
    assert!(
        css.contains(r#".v-menuhost:where([data-slot="select"]) {"#),
        "expected scoped Select menuhost base selector"
    );
    assert!(
        !css.contains("\n.v-menuhost {"),
        "unexpected unscoped .v-menuhost base rule in bundle"
    );
}
