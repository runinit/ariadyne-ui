//! Normalization, controls and accessible relationships for SculptureOrbit.

use crate::common;

use ariadyne_ui::ui::{
    SculptureOrbit, SculptureOrbitState, SculptureView, normalize_sculpture_view,
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn view(turn: f64, pitch: f64, zoom: f64) -> SculptureView {
    SculptureView { turn, pitch, zoom }
}

#[test]
fn wraps_turn_and_limits_pitch_and_scale() {
    for (input, expected) in [
        (view(725.0, 999.0, f64::INFINITY), view(5.0, 80.0, 1.0)),
        (view(-725.0, -999.0, 0.1), view(-5.0, -80.0, 0.6)),
        (view(180.0, 12.0, 2.0), view(-180.0, 12.0, 1.15)),
        (view(-180.0, -3.0, 0.85), view(-180.0, -3.0, 0.85)),
        (
            view(f64::NAN, f64::NEG_INFINITY, f64::NAN),
            view(0.0, 0.0, 1.0),
        ),
    ] {
        assert_eq!(normalize_sculpture_view(input), expected);
    }
}

fn stage(state: SculptureOrbitState) -> Element {
    rsx! { span { "{state.turn}/{state.pitch}/{state.zoom}/{state.interacting}" } }
}

fn attribute<'a>(tag: &'a str, name: &str) -> &'a str {
    let Some((_, rest)) = tag.split_once(&format!("{name}=\"")) else {
        panic!("missing attribute {name} in {tag}");
    };
    let Some((value, _)) = rest.split_once('"') else {
        panic!("unterminated attribute {name} in {tag}");
    };
    value
}

#[test]
fn labelled_controls_and_help_reference_their_own_elements() {
    let html = render(|| {
        rsx! {
            SculptureOrbit { render: stage, class: "custom", id: "preview", default_value: view(375.0, 90.0, 0.8) }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-sculpture-orbit custom""#,
            r#"id="preview""#,
            r#"data-slot="sculpture-orbit""#,
            r#"role="group""#,
            r#"aria-label="Sculpture view""#,
            r#"aria-label="Sculpture view: rotation""#,
            r#"data-slot="sculpture-orbit-viewport""#,
            r#"tabindex="0""#,
            r#"aria-label="Turn and tilt""#,
            r#"aria-label="Turn left""#,
            r#"aria-label="Turn right""#,
            r#"aria-label="Tilt up""#,
            r#"aria-label="Tilt down""#,
            r#"role="slider""#,
            "Zoom",
            "80%",
            "Reset view",
            "15/80/0.8/false",
        ],
    );
    let tag = |slot: &str| {
        let Some(part) = html
            .split('<')
            .find(|part| part.contains(&format!(r#"data-slot="{slot}""#)))
        else {
            panic!("missing slot {slot} in {html}");
        };
        part
    };
    let viewport = tag("sculpture-orbit-viewport");
    assert_has(viewport, &[r#"role="group""#, r#"tabindex="0""#]);
    assert_lacks(viewport, &["aria-disabled", "data-dragging"]);
    let help = attribute(viewport, "aria-describedby");
    let zoom = attribute(tag("slider-thumb"), "aria-labelledby");
    assert_eq!(attribute(tag("typography-meta"), "id"), help);
    assert_eq!(attribute(tag("label"), "id"), zoom);
    assert_ne!(help, zoom);
    assert_has(
        &html,
        &[
            &format!("id=\"{help}\""),
            &format!("id=\"{zoom}\""),
            "Drag to turn.",
        ],
    );
    assert_lacks(&html, &["data-dragging", r#"data-disabled="true""#]);
}

#[test]
fn disabled_viewport_and_buttons_keep_the_controlled_view() {
    let html = render(|| {
        let disabled = use_signal(|| true);
        rsx! {
            SculptureOrbit {
                render: stage, disabled, label: "Model", value: view(-370.0, -90.0, 2.0),
                default_value: view(10.0, 20.0, 0.7),
            }
        }
    });
    let Some(viewport) = html
        .split('<')
        .find(|tag| tag.contains("sculpture-orbit-viewport"))
    else {
        panic!("missing sculpture-orbit-viewport in {html}");
    };
    assert_has(
        viewport,
        &[
            r#"aria-label="Model: rotation""#,
            r#"aria-disabled="true""#,
            r#"tabindex="-1""#,
        ],
    );
    assert_has(
        &html,
        &[r#"data-disabled="true""#, "-10/-80/1.15/false", "115%"],
    );
    assert_eq!(html.matches("<button").count(), 5);
    for button in html.split("<button").skip(1) {
        let Some((open_tag, _)) = button.split_once('>') else {
            panic!("unterminated button tag in {html}");
        };
        assert_has(open_tag, &[r#"aria-disabled="true""#, " disabled"]);
    }
    assert_lacks(&html, &["data-dragging"]);
}
