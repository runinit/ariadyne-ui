//! Geometry-derived material previews before GPU initialization.

use crate::common;

use ariadyne_ui::ui::{
    GlassSculpture, MaterialEffect, SculptureStage,
    sculpture_core::{GlyphTone, SculptureGeometryInput},
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

const FLOW: MaterialEffect = MaterialEffect::Flow {
    distortion: 1.,
    chromatic: 0.5,
    spread: 0.14,
    settle: 1.,
    swirl: 0.35,
    pulse: 0.,
};

const POINTS: MaterialEffect = MaterialEffect::Particle {
    count: 3600.,
    size: 2.3,
    strength: 1.,
    radius: 0.4,
    spring: 1.,
    damping: 1.,
    swirl: 0.35,
    pulse: 0.,
};

#[test]
fn all_materials_have_static_previews() {
    let glass = render(|| rsx! { GlassSculpture { paused: true } });
    let flow = render(|| rsx! { SculptureStage { effect: FLOW, paused: true } });
    let points = render(|| rsx! { SculptureStage { effect: POINTS, paused: true } });
    for (kind, html) in [("glass", glass), ("flow", flow), ("particle", points)] {
        assert_has(
            &html,
            &[
                &format!("data-slot=\"{kind}-sculpture\""),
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
}

fn invalid() -> SculptureGeometryInput {
    SculptureGeometryInput {
        positions: vec![1., 2., f32::NAN],
        ..Default::default()
    }
}

#[test]
fn invalid_geometry_reports_an_error_instead_of_a_substitute_shape() {
    for html in [
        render(|| rsx! { GlassSculpture { geometry: invalid() } }),
        render(|| rsx! { SculptureStage { effect: FLOW, geometry: invalid() } }),
        render(|| rsx! { SculptureStage { effect: POINTS, geometry: invalid() } }),
    ] {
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
}

#[test]
fn caller_controls_the_stage_root() {
    let html = render(|| {
        rsx! {
            SculptureStage { effect: FLOW, tone: GlyphTone::Moss, class: "extra", id: "current", "data-slot": "custom" }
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
