//! SSR markup contract tests for the `conversation_panel` re-export wrapper.

use crate::common;

use ariadyne_ui::ui::conversation_panel::{ConversationPanel, ConversationPanelProps};
use ariadyne_ui::ui::{OrganismMessage, OrganismMessageFrom, OrganismState};
use dioxus::prelude::*;

#[test]
fn wrapper_renders_conversation_panel_semantics() {
    let html = common::render(|| {
        rsx! {
            ConversationPanel {}
        }
    });
    assert!(html.contains(r#"data-slot="organism-composition""#));
    assert!(html.contains(r#"data-kind="chat""#));
    assert!(html.contains(r#"role="log""#));
    assert!(html.contains(r#"aria-label="Studio conversation""#));
    assert_eq!(html.matches(r#"data-slot="bubble-content""#).count(), 3);
    assert!(html.contains(r#"aria-label="Your message""#));
    assert!(html.contains(r#"aria-label="Send message""#));
    assert!(html.contains(r#"aria-label="Clear conversation""#));
    assert!(html.contains(r#"role="status""#));
    assert!(html.contains("disabled"));
}

#[test]
fn wrapper_forwards_overrides_and_state() {
    let _check_props_reexport: Option<ConversationPanelProps> = None;
    let html = common::render(|| {
        rsx! {
            ConversationPanel {
                id: "my-chat",
                class: "extra-chat",
                "aria-label": "Support conversation",
                name: "Design sync",
                description: "Notes for this review",
                default_state: OrganismState {
                    draft: "Hello team".to_owned(),
                    messages: vec![OrganismMessage::new(
                        "m1",
                        OrganismMessageFrom::Agent,
                        "Ready when you are.",
                    )],
                    ..Default::default()
                },
            }
        }
    });
    assert!(html.contains(r#"id="my-chat""#));
    assert!(html.contains("v-organism extra-chat"));
    assert!(html.contains(r#"aria-label="Support conversation""#));
    assert!(html.contains("Design sync"));
    assert!(html.contains("Notes for this review"));
    assert!(html.contains("Ready when you are."));
    assert!(html.contains(r#"value="Hello team""#));
}
