//! SSR markup contract tests for the `focus_session` re-export wrapper.

use crate::common;

use ariadyne_ui::ui::{
    OrganismState,
    focus_session::{FocusSession, FocusSessionProps},
};
use dioxus::prelude::*;

#[test]
fn focus_session_wrapper_renders_timer_defaults_and_paused_resume_state() {
    let html = common::render(|| {
        rsx! {
            FocusSession {
                duration_seconds: 300.0,
            }
        }
    });
    assert!(html.contains(r#"data-slot="organism-composition""#));
    assert!(html.contains(r#"data-kind="focus""#));
    assert!(html.contains(r#"role="timer""#));
    assert!(html.contains(r#"aria-live="off""#));
    assert!(html.contains(r#"aria-label="5 minutes 0 seconds remaining""#));
    assert!(html.contains("05<span>:</span>00"));
    assert!(html.contains("Start focusing"));
    assert!(html.contains("Ready when you are."));
    assert!(html.contains(r#"aria-label="Reset focus session""#));
    assert!(html.contains(r#"aria-label="Focus session progress""#));
    assert!(html.contains("No sound, no notifications."));

    let paused = common::render(|| {
        rsx! {
            FocusSession {
                duration_seconds: 300.0,
                default_state: OrganismState {
                    focus_remaining_seconds: Some(123),
                    ..Default::default()
                },
            }
        }
    });
    assert!(paused.contains(r#"aria-label="2 minutes 3 seconds remaining""#));
    assert!(paused.contains("02<span>:</span>03"));
    assert!(paused.contains("Resume"));
    assert!(paused.contains("Take your time. Come back ready."));
}

#[test]
fn focus_session_wrapper_forwards_props_and_caller_overrides() {
    let props_type_check: Option<FocusSessionProps> = None;
    assert!(props_type_check.is_none());

    let html = common::render(|| {
        rsx! {
            FocusSession {
                id: "my-focus",
                class: "extra-focus",
                "aria-label": "Custom focus session",
                name: "Deep writing",
                description: "Draft one clear section.",
                duration_seconds: 0.0,
                assembled: false,
            }
        }
    });
    assert!(html.contains(r#"id="my-focus""#));
    assert!(html.contains(r#"v-organism extra-focus"#));
    assert!(html.contains(r#"aria-label="Custom focus session""#));
    assert!(html.contains("Deep writing"));
    assert!(html.contains("Draft one clear section."));
    assert!(html.contains(r#"aria-label="0 minutes 1 seconds remaining""#));
    assert!(html.contains("00<span>:</span>01"));
    assert!(html.contains(r#"data-assembled="false""#));
    assert!(html.contains(r#"data-settled="false""#));
}
