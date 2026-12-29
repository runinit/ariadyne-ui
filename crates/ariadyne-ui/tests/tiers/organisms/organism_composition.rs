//! SSR markup contract tests for `OrganismComposition` and its aliases.

use crate::common;

use ariadyne_ui::ui::{
    ActionDock, ConversationPanel, FocusSession, InviteCard, OrganismComposition, OrganismKind,
    OrganismParticipant, OrganismRsvp, OrganismState, ProfileCard, WorkSidePanel,
};
use dioxus::prelude::*;

#[test]
fn profile_uses_native_actions_without_permanent_form_and_expands_input_group() {
    let html = common::render(|| {
        rsx! {
            OrganismComposition { kind: OrganismKind::Profile }
        }
    });
    assert!(html.contains(r#"data-slot="organism-composition""#));
    assert!(html.contains(r#"data-kind="profile""#));
    assert!(html.contains(r#"data-assembly-part="cover""#));
    assert!(html.contains(r#"data-slot="card""#));
    assert!(html.contains(r#"data-assembly-part="primary""#));
    assert!(html.contains(r#"aria-pressed="false""#));
    assert!(html.contains(r#"aria-expanded="false""#));
    assert!(html.contains(r#"aria-label="Save profile""#));
    assert!(!html.contains("<input"));

    let expanded = common::render(|| {
        rsx! {
            ProfileCard {
                default_state: OrganismState {
                    profile_composer: true,
                    ..Default::default()
                },
            }
        }
    });
    assert!(expanded.contains(r#"data-slot="input-group""#));
    assert!(expanded.contains(r#"data-slot="input-group-input""#));
    assert!(expanded.contains(r#"data-slot="input-group-button""#));
    assert!(expanded.contains(r#"aria-label="Write a note""#));
    assert!(expanded.contains(r#"aria-label="Save note""#));
    assert!(expanded.contains(r#"aria-expanded="true""#));
}

#[test]
fn side_panel_dock_and_chat_preserve_native_semantics() {
    let panel = common::render(|| {
        rsx! {
            WorkSidePanel {}
        }
    });
    assert!(panel.contains(r#"data-kind="side-panel""#));
    assert_eq!(panel.matches(r#"data-slot="item-item""#).count(), 3);
    assert_eq!(panel.matches(r#"data-complete="true""#).count(), 1);
    assert_eq!(panel.matches(r#"aria-pressed="true""#).count(), 1);
    assert!(panel.contains("1 / 3"));
    assert!(panel.contains("33%"));
    assert!(panel.contains("Start fresh"));

    let dock = common::render(|| {
        rsx! {
            ActionDock {}
        }
    });
    assert!(dock.contains(r#"data-kind="dock""#));
    assert!(dock.contains(r#"v-organism v-seg"#));
    assert!(dock.contains(r#"aria-label="Files""#));
    assert!(dock.contains(r#"role="status""#));
    assert!(!dock.contains("<input"));

    let chat = common::render(|| {
        rsx! {
            ConversationPanel {}
        }
    });
    assert!(chat.contains(r#"data-kind="chat""#));
    assert_eq!(chat.matches(r#"data-slot="bubble-content""#).count(), 3);
    assert_eq!(chat.matches("v-organism__bubble").count(), 3);
    assert!(chat.contains(r#"class="v-bubble -me v-organism__bubble""#));
    assert!(chat.contains(r#"role="log""#));
    assert!(chat.contains(r#"aria-label="Studio conversation""#));
    assert!(chat.contains(r#"aria-label="Your message""#));
    assert!(chat.contains(r#"aria-label="Send message""#));
    assert!(chat.contains(r#"aria-label="Clear conversation""#));
    assert!(chat.contains("disabled"));
}

#[test]
fn focus_and_invite_expose_native_controls_and_local_state() {
    let focus = common::render(|| {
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
    assert!(focus.contains(r#"role="timer""#));
    assert!(focus.contains(r#"aria-live="off""#));
    assert!(focus.contains(r#"aria-label="2 minutes 3 seconds remaining""#));
    assert!(focus.contains("02<span>:</span>03"));
    assert!(focus.contains("Resume"));
    assert!(focus.contains(r#"aria-label="Reset focus session""#));
    assert!(focus.contains("No sound, no notifications."));

    let invite = common::render(|| {
        rsx! {
            InviteCard {
                invite_date: "Friday",
                participants: vec![OrganismParticipant::new("Mia", "M")],
                default_state: OrganismState {
                    rsvp: Some(OrganismRsvp::Yes),
                    ..Default::default()
                },
            }
        }
    });
    assert!(invite.contains(r#"aria-pressed="true""#));
    assert!(invite.contains(r#"aria-pressed="false""#));
    assert!(invite.contains(r#"aria-label="Mia""#));
    assert!(invite.contains("Friday"));
    assert!(invite.contains("Count me in"));
    assert!(
        invite.contains("re in · saved on this page."),
        "missing RSVP status in invite markup: {invite}"
    );
}

#[test]
fn dashboard_alias_particles_canvas_and_caller_overrides_render() {
    #[allow(deprecated)]
    let html = common::render(|| {
        rsx! {
            ariadyne_ui::ui::CompactDashboard {
                id: "custom-board",
                class: "extra-board",
                "aria-label": "Custom task board",
                particle_count: 64,
                assembled: false,
            }
        }
    });
    assert!(html.contains(r#"data-kind="dashboard""#));
    assert!(html.contains(r#"id="custom-board""#));
    assert!(html.contains(r#"v-organism extra-board"#));
    assert!(html.contains(r#"aria-label="Custom task board""#));
    assert!(html.contains(r#"data-particle-count="64""#));
    assert!(html.contains(r#"data-assembled="false""#));
    assert!(html.contains(r#"data-settled="false""#));
    assert!(html.contains(r#"data-slot="assembly-particles""#));
    assert!(html.contains(r#"<canvas"#));
}
