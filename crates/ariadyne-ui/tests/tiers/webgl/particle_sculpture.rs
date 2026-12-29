//! Geometry-derived static previews and error states for ParticleSculpture.

use crate::common;

use ariadyne_ui::ui::{
    ParticleSculpture,
    sculpture_core::{GlyphTone, SculptureGeometryInput},
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn particle_sculpture_has_static_preview_before_gpu_initialization() {
    let html = render(|| rsx! { ParticleSculpture { paused: true } });
    assert_has(
        &html,
        &[
            "data-slot=\"particle-sculpture\"",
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
        let invalid = SculptureGeometryInput {
            positions: vec![1., 2., f32::NAN],
            ..Default::default()
        };
        rsx! { ParticleSculpture { geometry: invalid } }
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
fn caller_controls_the_particle_sculpture_root() {
    let html = render(|| {
        rsx! {
            ParticleSculpture {
                tone: GlyphTone::Moss,
                class: "extra",
                id: "points",
                "data-slot": "custom",
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-material-sculpture",
            "extra",
            "id=\"points\"",
            "data-tone=\"moss\"",
            "data-slot=\"custom\"",
        ],
    );
    assert_lacks(&html, &["data-slot=\"particle-sculpture\""]);
}
