//! SSR markup contract tests for the `work_side_panel` re-export wrapper.

use crate::common;

use ariadyne_ui::ui::work_side_panel::{WorkSidePanel, WorkSidePanelProps};
use ariadyne_ui::ui::{OrganismItem, OrganismState};
use dioxus::prelude::*;

#[test]
fn work_side_panel_wrapper_renders_default_task_panel_semantics() {
    let html = common::render(|| {
        rsx! {
            WorkSidePanel {}
        }
    });
    assert!(html.contains(r#"data-slot="organism-composition""#));
    assert!(html.contains(r#"data-kind="side-panel""#));
    assert_eq!(html.matches(r#"data-slot="item-item""#).count(), 3);
    assert_eq!(html.matches(r#"data-complete="true""#).count(), 1);
    assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 1);
    assert_eq!(html.matches(r#"aria-pressed="false""#).count(), 2);
    assert!(html.contains(r#"aria-label="Completed tasks""#));
    assert!(html.contains("1 / 3"));
    assert!(html.contains("33%"));
    assert!(html.contains("A few good steps forward"));
    assert!(html.contains("Start fresh"));
}

#[test]
fn work_side_panel_wrapper_forwards_props_state_and_caller_overrides() {
    let _props_type_check: fn(WorkSidePanelProps) = |_| {};

    let html = common::render(|| {
        rsx! {
            WorkSidePanel {
                id: "my-work-panel",
                class: "custom-panel",
                "aria-label": "Sprint checklist",
                description: "SPRINT 12",
                items: vec![
                    OrganismItem::new("spec", "Finalize spec")
                        .with_description("Confirm edge cases"),
                    OrganismItem::new("ship", "Ship build")
                        .with_description("Publish release notes"),
                ],
                default_state: OrganismState {
                    completed: vec!["spec".to_owned(), "ship".to_owned()],
                    ..Default::default()
                },
            }
        }
    });
    assert!(html.contains(r#"id="my-work-panel""#));
    assert!(html.contains(r#"v-organism custom-panel"#));
    assert!(html.contains(r#"aria-label="Sprint checklist""#));
    assert!(html.contains("SPRINT 12"));
    assert_eq!(html.matches(r#"data-slot="item-item""#).count(), 2);
    assert_eq!(html.matches(r#"data-complete="true""#).count(), 2);
    assert!(html.contains("2 / 2"));
    assert!(html.contains("100%"));
    assert!(html.contains("Look at that. All done."));
}
