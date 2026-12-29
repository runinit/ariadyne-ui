//! SSR markup contract tests for the `invite_card` wrapper re-export.

use crate::common;

use ariadyne_ui::ui::invite_card::{InviteCard, InviteCardProps};
use ariadyne_ui::ui::{OrganismParticipant, OrganismRsvp, OrganismState};
use dioxus::prelude::*;

#[test]
fn invite_card_reexport_matches_organism_props_and_renders_defaults() {
    let _props_type_check: Option<InviteCardProps> = None;

    let html = common::render(|| {
        rsx! {
            InviteCard {}
        }
    });
    assert!(html.contains(r#"data-slot="organism-composition""#));
    assert!(html.contains(r#"data-kind="invite""#));
    assert!(html.contains(r#"data-assembly-part="cover""#));
    assert!(html.contains(r#"data-assembly-part="primary""#));
    assert!(html.contains(r#"data-assembly-part="secondary""#));
    assert!(html.contains("A little studio time."));
    assert!(html.contains("Friday, 18 September"));
    assert!(html.contains("15:00–16:00"));
    assert!(html.contains("The studio · online"));
    assert!(html.contains("Your RSVP stays on this page."));
    assert!(html.contains("be there"));
    assert!(html.contains("Maybe next time"));
    assert_eq!(html.matches(r#"aria-pressed="false""#).count(), 2);
}

#[test]
fn invite_card_exposes_native_rsvp_state_participants_and_caller_overrides() {
    let html = common::render(|| {
        rsx! {
            InviteCard {
                id: "studio-invite",
                class: "extra-invite",
                "aria-label": "Studio invitation",
                name: "An afternoon of making",
                description: "Bring a small idea. Leave with a little momentum.",
                invite_date: "Friday",
                invite_time: "15:00–16:00",
                invite_location: "Studio room · online",
                participants: vec![
                    OrganismParticipant::new("Mira", "MK"),
                    OrganismParticipant::new("Theo", "TN"),
                    OrganismParticipant::new("Asha", "AS"),
                ],
                default_state: OrganismState {
                    rsvp: Some(OrganismRsvp::Yes),
                    ..Default::default()
                },
            }
        }
    });
    assert!(html.contains(r#"id="studio-invite""#));
    assert!(html.contains(r#"v-organism extra-invite"#));
    assert!(html.contains(r#"aria-label="Studio invitation""#));
    assert!(html.contains("An afternoon of making"));
    assert!(html.contains("Bring a small idea. Leave with a little momentum."));
    assert!(html.contains("Friday"));
    assert!(html.contains("Studio room · online"));
    assert!(html.contains(r#"aria-label="Mira""#));
    assert!(html.contains(r#"aria-label="Theo""#));
    assert!(html.contains(r#"aria-label="Asha""#));
    assert_eq!(html.matches(r#"data-slot="avatar""#).count(), 3);
    assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 1);
    assert_eq!(html.matches(r#"aria-pressed="false""#).count(), 1);
    assert!(html.contains("Count me in"));
    assert!(
        html.contains("re in · saved on this page."),
        "missing RSVP status in invite markup: {html}"
    );
}
