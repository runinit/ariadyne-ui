//! Server-rendered markup of `MessageScroller` and `MessageScrollerJump`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_scroller_inside_scroll_area_with_upstream_slots_and_parts() {
    let html = render(|| {
        rsx! {
            MessageScroller {
                style: "height:260px",
                aria_label: "Conversation thread",
                div { class: "v-bubble", "Hello there." }
                MessageScrollerJump {}
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-scroll v-message-scroll-root""#,
            r#"data-slot="scroll-area""#,
            r#"height:260px"#,
            r#"class="v-scroll__viewport v-scroller""#,
            r#"data-slot="message-scroller""#,
            r#"data-part="viewport""#,
            r#"data-scroller="""#,
            r#"data-state="attached""#,
            r#"tabindex="0""#,
            r#"aria-label="Conversation thread""#,
            r#"class="v-scroller__content""#,
            "Hello there.",
            r#"data-slot="message-scroller-jump""#,
            r#"data-part="trigger""#,
            "v-btn -secondary -sm v-scroller__jump",
            "hidden=",
            "Jump to latest",
        ],
    );
}

#[test]
fn routes_style_to_root_and_other_attributes_to_viewport() {
    let html = render(|| {
        rsx! {
            MessageScroller {
                id: "thread-1",
                class: "extra-viewport",
                style: "height:240px;max-width:480px",
                aria_label: "Team chat",
                "data-testid": "chat-scroller",
                tabindex: "-1",
                div { "Message body" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-scroll v-message-scroll-root""#,
            r#"height:240px;max-width:480px"#,
            r#"class="v-scroll__viewport v-scroller extra-viewport""#,
            r#"id="thread-1""#,
            r#"aria-label="Team chat""#,
            r#"data-testid="chat-scroller""#,
            r#"tabindex="-1""#,
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"aria-label="Scrollable content""#,
            r#"id="thread-1" class="v-scroll v-message-scroll-root""#,
        ],
    );
}

#[test]
fn jump_button_forwards_custom_label_variants_and_caller_attributes() {
    let html = render(|| {
        rsx! {
            MessageScroller {
                MessageScrollerJump {
                    id: "jump-btn",
                    variant: ButtonVariant::Accent,
                    size: ButtonSize::Lg,
                    class: "custom-jump",
                    disabled: true,
                    aria_label: "Scroll to newest message",
                    "New messages"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="jump-btn""#,
            "v-btn -accent -lg v-scroller__jump custom-jump",
            r#"data-slot="message-scroller-jump""#,
            r#"data-part="trigger""#,
            r#"aria-label="Scroll to newest message""#,
            r#"disabled="true""#,
            "New messages",
        ],
    );
    assert_lacks(&html, &["Jump to latest"]);
}

#[test]
fn standalone_jump_button_renders_hidden_without_context() {
    let html = render(|| {
        rsx! {
            MessageScrollerJump { id: "orphan-jump" }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="orphan-jump""#,
            r#"data-slot="message-scroller-jump""#,
            "hidden=",
            "Jump to latest",
        ],
    );
}
