//! Server-rendered dither sculpture stills and invalid geometry feedback.

use crate::common;

use ariadyne_ui::ui::{DitherPattern, DitherSculpture, SculptureGeometryInput};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn triangle() -> SculptureGeometryInput {
    SculptureGeometryInput {
        positions: vec![0., 0., 0., 2., 0., 0., 0., 2., 0.],
        triangles: Some(vec![0, 1, 2]),
        normals: None,
    }
}

#[test]
fn custom_mesh_renders_dither_print_still() {
    let html = render(|| {
        rsx! {
            DitherSculpture {
                geometry: triangle(),
                pattern: DitherPattern::Halftone,
                paused: true,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="dither-sculpture""#,
            r#"data-slot="sculpture-print-still""#,
            r#"data-form="custom""#,
            r#"aria-hidden="true""#,
            " inert=true",
            r#"data-moving="false""#,
            "<svg",
            "<path",
            r#"fill="currentColor""#,
        ],
    );
    assert_lacks(&html, &[r#" d="""#, "<pre"]);
    assert!(html.len() > 600);
}

#[test]
fn invalid_mesh_exposes_a_status_message() {
    let html = render(|| {
        rsx! {
            DitherSculpture {
                geometry: SculptureGeometryInput::default(),
                aria_hidden: "true",
                inert: true,
                role: "presentation",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-renderer="error""#,
            r#"role="status""#,
            "sculpture-error",
            "Use 3–16,000 vertices",
        ],
    );
    assert_lacks(&html, &["aria-hidden", " inert", "<svg", "<pre"]);
}

#[test]
fn root_merges_caller_attributes() {
    let html = render(|| {
        rsx! {
            DitherSculpture {
                id: "dither-preview",
                class: "custom",
                style: "height:210px",
                color: "red",
                "data-tone": "sky",
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-sculpture-surface",
            "v-dither-sculpture",
            "custom",
            "height:210px",
            "color:red",
            r#"id="dither-preview""#,
            r#"data-tone="sky""#,
        ],
    );
    assert_lacks(&html, &[r#"data-tone="rose""#]);
}
