//! SSR markup contract tests for the `profile_card` re-export wrapper.

use crate::common;

use ariadyne_ui::ui::{
    OrganismState,
    profile_card::{ProfileCard, ProfileCardProps},
};
use dioxus::prelude::*;

#[test]
fn profile_card_reexport_renders_default_profile_semantics_and_overrides() {
    let _: fn(ProfileCardProps) -> Element = ProfileCard;

    let html = common::render(|| {
        rsx! {
            ProfileCard {
                id: "profile-wrapper",
                name: "Ada Lovelace",
                initials: "AL",
                "data-testid": "custom-profile",
            }
        }
    });
    assert!(html.contains(r#"data-slot="organism-composition""#));
    assert!(html.contains(r#"data-kind="profile""#));
    assert!(html.contains(r#"id="profile-wrapper""#));
    assert!(html.contains(r#"data-testid="custom-profile""#));
    assert!(html.contains("Ada Lovelace"));
    assert!(html.contains("AL"));
    assert!(html.contains(r#"data-assembly-part="cover""#));
    assert!(html.contains(r#"data-assembly-part="primary""#));
    assert!(html.contains(r#"aria-pressed="false""#));
    assert!(html.contains(r#"aria-expanded="false""#));
    assert!(html.contains(r#"aria-label="Save profile""#));
    assert!(!html.contains("<input"));
}

#[test]
fn profile_card_reexport_supports_expanded_composer_and_toggled_state() {
    let html = common::render(|| {
        rsx! {
            ProfileCard {
                default_state: OrganismState {
                    following: true,
                    saved: true,
                    profile_composer: true,
                    ..Default::default()
                },
            }
        }
    });
    assert!(html.contains("Following"));
    assert!(html.contains(r#"aria-expanded="true""#));
    assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 2);
    assert!(html.contains(r#"data-slot="input-group""#));
    assert!(html.contains(r#"aria-label="Write a note""#));
    assert!(html.contains(r#"aria-label="Save note""#));
}
