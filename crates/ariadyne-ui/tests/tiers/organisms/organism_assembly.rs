//! SSR markup contract tests for `OrganismAssembly`.

use crate::common;

use ariadyne_ui::ui::{OrganismAssembly, OrganismAssemblyCompositionProps, OrganismKind};
use dioxus::prelude::*;

#[test]
fn studio_exposes_six_named_choices_and_explicit_playback_controls() {
    let html = common::render(|| rsx! { OrganismAssembly {} });
    assert!(html.contains(r#"data-slot="organism-assembly""#));
    assert!(html.contains(r#"data-phase="scattered""#));
    assert!(html.contains(r#"role="group""#));
    assert!(html.contains(r#"aria-label="Choose a composition""#));
    assert!(html.contains(r#"aria-label="Replay assembly""#));
    assert!(html.contains(r#"data-particle-count="144""#));
    assert!(html.contains(r#"data-assembled="false""#));
    assert!(html.contains(r#"role="status">Ready to assemble</span>"#));
    assert!(!html.contains("Eight little parts"));

    let mut pos = 0;
    for (kind, label) in [
        ("profile", "Profile"),
        ("side-panel", "Panel"),
        ("dock", "Dock"),
        ("chat", "Chat"),
        ("focus", "Focus"),
        ("invite", "Invite"),
    ] {
        let attr = format!(r#"data-assembly-choice="{kind}""#);
        let found = html[pos..]
            .find(&attr)
            .unwrap_or_else(|| panic!("missing choice {kind}"));
        pos += found;
        assert!(html[pos..].contains(label), "missing label {label}");
    }

    assert!(html.contains(r#"aria-pressed="true""#));
    assert!(html.contains(r#"aria-controls="organism-assembly-"#));
    assert!(html.contains("Assemble"));
}

#[test]
fn default_assembled_and_dashboard_value_emit_expected_state_and_selection() {
    let html = common::render(|| {
        rsx! {
            OrganismAssembly {
                value: OrganismKind::Dashboard,
                default_assembled: true,
            }
        }
    });
    assert!(html.contains(r#"data-phase="usable""#));
    assert!(html.contains(r#"data-kind="dashboard""#));
    assert!(html.contains(r#"data-assembled="true""#));
    assert!(html.contains(r#"role="status">Panel ready</span>"#));
    assert!(html.contains("Scatter"));

    // Panel (side-panel) must be the pressed chooser button for historical dashboard.
    let marker = html
        .find(r#"data-assembly-choice="side-panel""#)
        .expect("side-panel choice");
    let start = html[..marker].rfind("<button").expect("opening button");
    let end = html[marker..].find("</button>").expect("closing button");
    let button = &html[start..marker + end];
    assert!(button.contains(r#"aria-pressed="true""#), "got: {button}");
    assert!(button.contains("-accent"), "got: {button}");
}

#[test]
fn supports_curated_compositions_composition_props_and_caller_overrides() {
    let html = common::render(|| {
        rsx! {
            OrganismAssembly {
                id: "custom-studio",
                class: "extra-studio",
                style: "max-width:420px",
                "data-testid": "studio-root",
                default_value: OrganismKind::Chat,
                compositions: vec![OrganismKind::Chat, OrganismKind::Invite],
                composition_props: OrganismAssemblyCompositionProps {
                    particle_count: Some(0),
                    name: Some("Team Room".to_owned()),
                    ..Default::default()
                },
            }
        }
    });
    assert!(html.contains(r#"id="custom-studio""#));
    assert!(html.contains("v-organism-assembly extra-studio"));
    assert!(html.contains("max-width:420px"));
    assert!(html.contains(r#"data-testid="studio-root""#));
    assert!(html.contains(r#"data-kind="chat""#));
    assert!(html.contains(r#"data-particle-count="0""#));
    assert!(html.contains(r#"aria-label="Team Room""#));

    assert!(html.contains(r#"data-assembly-choice="chat""#));
    assert!(html.contains(r#"data-assembly-choice="invite""#));
    assert!(!html.contains(r#"data-assembly-choice="profile""#));
    assert!(!html.contains(r#"data-assembly-choice="dock""#));
    assert!(!html.contains(r#"data-assembly-choice="focus""#));
    assert!(!html.contains(r#"data-assembly-choice="side-panel""#));
}
