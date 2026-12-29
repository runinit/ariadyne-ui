//! Server-rendered ink sculpture stills and invalid geometry feedback.

use crate::common;

use ariadyne_ui::ui::{InkSculpture, InkTreatment, SculptureGeometryInput};
use common::render;
use dioxus::prelude::*;

fn triangle() -> SculptureGeometryInput {
    SculptureGeometryInput {
        positions: vec![0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0, 0.0],
        triangles: Some(vec![0, 1, 2]),
        normals: None,
    }
}

#[test]
fn ink_sculpture_renders_valid_geometry_still() {
    let html = render(|| {
        rsx! {
            InkSculpture {
                geometry: triangle(),
                paused: true,
            }
        }
    });
    assert!(html.contains("<svg"), "{html}");
    assert!(
        html.contains(r#"data-slot="sculpture-print-still""#),
        "{html}"
    );
    assert!(html.contains(r#"data-slot="ink-sculpture""#), "{html}");
    assert!(html.contains(r#"data-form="custom""#), "{html}");
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    assert!(html.contains("inert"), "{html}");
    assert!(html.contains(r#"data-moving="false""#), "{html}");
    assert!(
        html.len() > 600,
        "expected rich SVG output, got len {}",
        html.len()
    );
}

#[test]
fn ink_sculpture_reports_invalid_geometry() {
    let html = render(|| {
        rsx! {
            InkSculpture {
                geometry: SculptureGeometryInput {
                    positions: vec![],
                    triangles: None,
                    normals: None,
                },
            }
        }
    });
    assert!(html.contains(r#"data-renderer="error""#), "{html}");
    assert!(html.contains(r#"role="status""#), "{html}");
    assert!(!html.contains(r#"aria-hidden="true""#), "{html}");
}

#[test]
fn ink_sculpture_forwards_caller_overrides() {
    let html = render(|| {
        rsx! {
            InkSculpture {
                geometry: triangle(),
                treatment: InkTreatment::Crosshatch,
                paused: true,
                class: "custom-ink",
                style: "height:240px",
                "data-testid": "ink-test",
            }
        }
    });
    assert!(html.contains("custom-ink"), "{html}");
    assert!(html.contains("height:240px"), "{html}");
    assert!(html.contains(r#"data-testid="ink-test""#), "{html}");
}
