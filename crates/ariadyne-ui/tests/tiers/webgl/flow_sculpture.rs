//! FlowSculpture SSR markup and validation tests.

use crate::common;

use ariadyne_ui::ui::{
    FlowSculpture,
    sculpture_core::{GlyphTone, SculptureGeometryInput},
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn flow_sculpture_has_static_preview() {
    let html = render(|| rsx! { FlowSculpture { paused: true } });
    assert_has(
        &html,
        &[
            "data-slot=\"flow-sculpture\"",
            "data-renderer=\"pending\"",
            "data-tone=\"sky\"",
            "data-moving=\"false\"",
            "<svg",
            "data-slot=\"material-still\"",
            "<path d=\"M",
            "fill=\"currentColor\"",
            "<canvas",
            "data-slot=\"material-canvas\"",
            "inert",
            "aria-hidden=\"true\"",
            "Static shape preview",
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity", "role=\"status\""]);
}

#[test]
fn invalid_geometry_reports_an_error_instead_of_a_substitute_shape() {
    let html = render(|| {
        let geometry = SculptureGeometryInput {
            positions: vec![1.0, 2.0, f32::NAN],
            ..Default::default()
        };
        rsx! { FlowSculpture { geometry } }
    });
    assert_has(
        &html,
        &[
            "role=\"status\"",
            "data-renderer=\"error\"",
            "data-slot=\"material-status\"",
            "<canvas",
        ],
    );
    assert_lacks(&html, &["<svg", "Static shape preview", "NaN", "Infinity"]);
}

#[test]
fn caller_controls_the_root() {
    let html = render(|| {
        rsx! {
            FlowSculpture {
                tone: GlyphTone::Moss,
                class: "extra",
                id: "current",
                "data-slot": "custom",
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-material-sculpture",
            "extra",
            "id=\"current\"",
            "data-tone=\"moss\"",
            "data-slot=\"custom\"",
        ],
    );
    assert_lacks(&html, &["data-slot=\"flow-sculpture\""]);
}
