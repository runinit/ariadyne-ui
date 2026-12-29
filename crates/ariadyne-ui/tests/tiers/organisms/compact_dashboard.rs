//! SSR markup contract tests for the `compact_dashboard` compatibility re-export wrapper.

use crate::common;

#[allow(deprecated)]
use ariadyne_ui::ui::compact_dashboard::{CompactDashboard, CompactDashboardProps};
use dioxus::prelude::*;

#[test]
fn compact_dashboard_reexport_renders_dashboard_composition() {
    #[allow(deprecated)]
    let html = common::render(|| {
        rsx! {
            CompactDashboard {}
        }
    });
    assert!(html.contains(r#"data-slot="organism-composition""#));
    assert!(html.contains(r#"data-kind="dashboard""#));
    assert!(html.contains(r#"data-assembled="true""#));
    assert!(html.contains(r#"data-settled="false""#));
    assert_eq!(html.matches(r#"data-slot="item-item""#).count(), 3);
    assert_eq!(html.matches(r#"data-complete="true""#).count(), 1);
    assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 1);
    assert!(html.contains("1 / 3"));
    assert!(html.contains("33%"));
    assert!(html.contains("Start fresh"));
}

#[test]
fn compact_dashboard_forwards_caller_overrides_and_props_type() {
    #[allow(deprecated)]
    let html = common::render(|| {
        rsx! {
            CompactDashboard {
                id: "legacy-board",
                class: "caller-board",
                "aria-label": "Legacy project board",
                particle_count: 32,
                assembled: false,
            }
        }
    });
    assert!(html.contains(r#"id="legacy-board""#));
    assert!(html.contains(r#"v-organism caller-board"#));
    assert!(html.contains(r#"aria-label="Legacy project board""#));
    assert!(html.contains(r#"data-particle-count="32""#));
    assert!(html.contains(r#"data-assembled="false""#));
    assert!(html.contains(r#"data-settled="false""#));
    assert!(html.contains(r#"<canvas"#));

    #[allow(deprecated)]
    fn _accepts_props(_: CompactDashboardProps) {}
}
