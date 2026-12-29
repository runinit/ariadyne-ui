//! SSR markup contract tests for the `action_dock` re-export wrapper.

use crate::common;

use ariadyne_ui::ui::action_dock::{ActionDock, ActionDockProps};
use ariadyne_ui::ui::{OrganismItem, OrganismState, icons};
use dioxus::prelude::*;

#[test]
fn wrapper_renders_dock_markup_with_native_buttons_and_status() {
    let html = common::render(|| {
        rsx! {
            ActionDock {}
        }
    });
    assert!(html.contains(r#"data-slot="organism-composition""#));
    assert!(html.contains(r#"data-kind="dock""#));
    assert!(html.contains(r#"v-organism v-seg"#));
    assert!(html.contains("YOUR EVERYDAY TOOLS"));
    assert!(html.contains(r#"aria-label="Home""#));
    assert!(html.contains(r#"aria-label="Files""#));
    assert!(html.contains(r#"aria-label="Inbox""#));
    assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 1);
    assert_eq!(html.matches(r#"aria-pressed="false""#).count(), 2);
    assert!(html.contains(r#"role="status""#));
    assert!(html.contains("Your place to begin"));
    assert!(!html.contains("<input"));
}

#[test]
fn wrapper_reexports_props_and_forwards_caller_overrides() {
    let _check_props_type: Option<ActionDockProps> = None;

    let html = common::render(|| {
        rsx! {
            ActionDock {
                id: "custom-dock",
                class: "extra-dock",
                "aria-label": "Workspace switcher",
                name: "QUICK JUMP",
                assembled: false,
                items: vec![
                    OrganismItem::new("overview", "Overview")
                        .with_description("Project summary")
                        .with_icon(icons::COMPASS),
                    OrganismItem::new("notes", "Notes")
                        .with_description("Shared drafts")
                        .with_icon(icons::FILE_TEXT),
                ],
                default_state: OrganismState {
                    selected: "notes".to_owned(),
                    ..Default::default()
                },
            }
        }
    });
    assert!(html.contains(r#"id="custom-dock""#));
    assert!(html.contains(r#"v-organism v-seg extra-dock"#));
    assert!(html.contains(r#"aria-label="Workspace switcher""#));
    assert!(html.contains(r#"data-assembled="false""#));
    assert!(html.contains("QUICK JUMP"));
    assert!(html.contains(r#"aria-label="Overview""#));
    assert!(html.contains(r#"aria-label="Notes""#));
    assert!(html.contains("Shared drafts"));
    assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 1);
    assert_eq!(html.matches(r#"aria-pressed="false""#).count(), 1);
}
